use super::game::Game;
use chess::{ChessMove, Color, Piece, Square};
use eframe::egui::*;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{ErrorEvent, MessageEvent, Worker};

#[path = "ui.rs"]
mod ui;

#[wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
    worker_url: Option<String>,
) -> Result<(), JsValue> {
    // Older cached HTML calls start with only the canvas.
    let worker_url = worker_url.unwrap_or_else(|| "./worker.js".into());
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(move |cc| Ok(Box::new(App::new(cc, worker_url)))),
        )
        .await
}

#[derive(Default)]
enum Reply {
    #[default]
    Pending,
    Move(ChessMove),
    Error,
}

struct Engine {
    worker: Worker,
    reply: Rc<RefCell<Reply>>,
    _message: Closure<dyn FnMut(MessageEvent)>,
    _error: Closure<dyn FnMut(ErrorEvent)>,
}

impl Engine {
    fn new(ctx: &Context, worker_url: &str) -> Result<Self, JsValue> {
        let worker = Worker::new(worker_url)?;
        let reply = Rc::new(RefCell::new(Reply::Pending));
        let (output, repaint) = (reply.clone(), ctx.clone());
        let message = Closure::new(move |evt: MessageEvent| {
            *output.borrow_mut() = evt
                .data()
                .as_string()
                .and_then(|s| s.parse().ok())
                .map_or(Reply::Error, Reply::Move);
            repaint.request_repaint();
        });
        worker.set_onmessage(Some(message.as_ref().unchecked_ref()));
        let (output, repaint) = (reply.clone(), ctx.clone());
        let error = Closure::new(move |_: ErrorEvent| {
            *output.borrow_mut() = Reply::Error;
            repaint.request_repaint();
        });
        worker.set_onerror(Some(error.as_ref().unchecked_ref()));
        Ok(Self {
            worker,
            reply,
            _message: message,
            _error: error,
        })
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.terminate();
    }
}

const MIN_REPLY_SECONDS: f64 = 0.5;

struct App {
    game: Game,
    human: Color,
    next_color: Color,
    depth: usize,
    flipped: bool,
    selected: Option<Square>,
    promotion: Option<(Square, Square)>,
    worker_url: String,
    engine: Option<Engine>,
    confirm_resign: bool,
    reply_after: Option<f64>,
    failed: bool,
    theme: usize,
    review: Option<usize>,
    motion: crate::motion::Motion,
    art: ui::Art,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, worker_url: String) -> Self {
        let depth = cc
            .integration_info
            .web_info
            .location
            .query_map
            .get("depth")
            .and_then(|values| values.first())
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|depth| (1..=crate::MAX_DEPTH).contains(depth))
            .unwrap_or(3);
        Self {
            game: Game::default(),
            human: Color::White,
            next_color: Color::White,
            depth,
            flipped: false,
            selected: None,
            promotion: None,
            worker_url,
            engine: None,
            confirm_resign: false,
            reply_after: None,
            failed: false,
            theme: 0,
            review: None,
            motion: Default::default(),
            art: ui::Art::new(&cc.egui_ctx),
        }
    }

    fn cancel(&mut self) {
        // Dropping a busy worker also discards its reply channel.
        if self.reply_after.is_some() || self.failed {
            self.engine = None;
        }
        self.confirm_resign = false;
        self.review = None;
        self.reply_after = None;
        self.failed = false;
        self.selected = None;
        self.promotion = None;
    }

    fn tick(&mut self, ctx: &Context) {
        if self.game.result.is_some() || self.game.board.side_to_move() == self.human || self.failed
        {
            return;
        }
        let now = ctx.input(|i| i.time);
        if let Some(deadline) = self.reply_after {
            // Run search and the presentation delay concurrently. Leave early
            // replies in the worker inbox so cancel() can discard them.
            if now < deadline {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(deadline - now));
                return;
            }
            let reply = self.engine.as_ref().unwrap().reply.take();
            if matches!(reply, Reply::Pending) {
                return;
            }
            self.reply_after = None;
            self.failed = !matches!(reply,Reply::Move(mv) if self.game.play(mv));
            return;
        }
        if self.engine.is_none() {
            self.engine = Engine::new(ctx, &self.worker_url).ok();
        }
        let mut request = self.depth.to_string();
        for ply in &self.game.history {
            request.push(' ');
            request.push_str(&ply.mv.to_string());
        }
        let sent = self
            .engine
            .as_ref()
            .is_some_and(|engine| engine.worker.post_message(&request.into()).is_ok());
        self.failed = !sent;
        self.reply_after = sent.then_some(now + MIN_REPLY_SECONDS);
    }

    fn choose(&mut self, sq: Square) {
        let board = &self.game.board;
        if self.game.result.is_some() || board.side_to_move() != self.human {
            return;
        }
        if board.color_on(sq) == Some(self.human) {
            self.selected = if self.selected == Some(sq) {
                None
            } else {
                Some(sq)
            };
        } else if let Some(from) = self.selected {
            let mv = ChessMove::new(from, sq, None);
            if board.legal(ChessMove::new(from, sq, Some(Piece::Queen))) {
                self.promotion = Some((from, sq));
            } else {
                self.game.play(mv);
                self.selected = None;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Keep the current position until the player confirms or cancels.
        if !self.confirm_resign {
            self.tick(ctx);
        }
        self.draw(ctx);
        if self.game.board.side_to_move() != self.human
            && !self.failed
            && !self.confirm_resign
            && self.reply_after.is_none()
            && self.game.result.is_none()
        {
            // A player move or new game just gave Schess the turn.
            ctx.request_repaint();
        }
    }
}
