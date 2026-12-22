use super::game::Game;
use chess::{ChessMove, Color, Piece, Square};
use eframe::egui::*;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{ErrorEvent, MessageEvent, Worker};

#[path = "ui.rs"]
mod ui;

#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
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
    fn new(ctx: &Context) -> Result<Self, JsValue> {
        let worker = Worker::new("./worker.js")?;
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

struct App {
    game: Game,
    human: Color,
    next_color: Color,
    depth: usize,
    flipped: bool,
    selected: Option<Square>,
    promotion: Option<(Square, Square)>,
    engine: Option<Engine>,
    thinking: bool,
    failed: bool,
    theme: usize,
    review: Option<usize>,
    art: ui::Art,
}

impl App {
    fn new(ctx: &Context) -> Self {
        Self {
            game: Game::default(),
            human: Color::White,
            next_color: Color::White,
            depth: 3,
            flipped: false,
            selected: None,
            promotion: None,
            engine: None,
            thinking: false,
            failed: false,
            theme: 0,
            review: None,
            art: ui::Art::new(ctx),
        }
    }

    fn cancel(&mut self) {
        // Dropping a busy worker also discards its reply channel.
        if self.thinking || self.failed {
            self.engine = None;
        }
        self.review = None;
        self.thinking = false;
        self.failed = false;
        self.selected = None;
        self.promotion = None;
    }

    fn tick(&mut self, ctx: &Context) {
        if self.game.result.is_some() || self.game.board.side_to_move() == self.human || self.failed
        {
            return;
        }
        if self.thinking {
            let reply = self.engine.as_ref().unwrap().reply.take();
            if matches!(reply, Reply::Pending) {
                return;
            }
            self.thinking = false;
            self.failed = !matches!(reply,Reply::Move(mv) if self.game.play(mv));
            return;
        }
        if self.engine.is_none() {
            self.engine = Engine::new(ctx).ok();
        }
        let mut request = self.depth.to_string();
        for ply in &self.game.history {
            request.push(' ');
            request.push_str(&ply.mv.to_string());
        }
        self.thinking = self
            .engine
            .as_ref()
            .is_some_and(|engine| engine.worker.post_message(&request.into()).is_ok());
        self.failed = !self.thinking;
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
        self.tick(ctx);
        self.draw(ctx);
        if self.game.board.side_to_move() != self.human
            && !self.failed
            && self.game.result.is_none()
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
    }
}
