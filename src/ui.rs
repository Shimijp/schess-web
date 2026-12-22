use super::*;
use chess::{EMPTY, File, MoveGen, Rank};
use std::collections::HashMap;

const BG: Color32 = rgb(37, 36, 34);
const PANEL: Color32 = rgb(49, 48, 46);
const EDGE: Color32 = rgb(72, 70, 65);
const BTN: Color32 = rgb(63, 62, 59);
const GOLD: Color32 = rgb(237, 187, 116);
const TEXT: Color32 = rgb(247, 245, 240);
const DIM: Color32 = rgb(187, 183, 175);
const THEMES: [(Color32, Color32, &str); 3] = [
    (rgb(240, 217, 181), rgb(181, 136, 99), "Walnut"),
    (rgb(238, 238, 210), rgb(118, 150, 86), "Green"),
    (rgb(222, 231, 238), rgb(111, 145, 171), "Blue"),
];
const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
const LEFT: Align2 = Align2::LEFT_CENTER;
const MID: Align2 = Align2::CENTER_CENTER;
const RIGHT: Align2 = Align2::RIGHT_CENTER;

fn label(
    p: &Painter,
    pos: Pos2,
    align: Align2,
    s: impl ToString,
    size: f32,
    color: Color32,
    bold: bool,
) {
    let family = if bold {
        FontFamily::Name("bold".into())
    } else {
        FontFamily::Proportional
    };
    p.text(pos, align, s.to_string(), FontId::new(size, family), color);
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn card(p: &Painter, r: Rect) {
    p.rect(r, 8, PANEL, Stroke::new(1_f32, EDGE), StrokeKind::Inside);
}
fn hit(ui: &mut Ui, r: Rect, id: &str) -> Response {
    ui.interact(r, ui.make_persistent_id(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}

pub(super) struct Art(HashMap<&'static str, TextureHandle>);
impl Art {
    pub(super) fn new(ctx: &Context) -> Self {
        let mut fonts = FontDefinitions::default();
        for (key, data, family) in [
            (
                "regular",
                include_bytes!("../assets/Lato-Regular.ttf").as_slice(),
                FontFamily::Proportional,
            ),
            (
                "bold",
                include_bytes!("../assets/Lato-Bold.ttf").as_slice(),
                FontFamily::Name("bold".into()),
            ),
        ] {
            fonts
                .font_data
                .insert(key.into(), FontData::from_static(data).into());
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, key.into());
        }
        ctx.set_fonts(fonts);
        let mut art = HashMap::new();
        macro_rules! load {
            ($size:literal, $($name:literal),+) => {$(
                art.insert($name,ctx.load_texture($name,ColorImage::from_rgba_premultiplied([$size,$size],
                    include_bytes!(concat!(env!("OUT_DIR"),"/",$name))),TextureOptions::LINEAR));
            )+}
        }
        load!(
            192, "w0", "w1", "w2", "w3", "w4", "w5", "b0", "b1", "b2", "b3", "b4", "b5"
        );
        load!(128, "logo");
        load!(
            64, "plus", "chip", "flag", "flip", "undo", "list", "link", "first", "back", "forward",
            "last"
        );
        Self(art)
    }

    fn image(&self, p: &Painter, key: &str, center: Pos2, size: f32, tint: Color32) {
        p.image(
            self.0[key].id(),
            Rect::from_center_size(center, Vec2::splat(size)),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            tint,
        );
    }
    fn piece(&self, p: &Painter, side: Color, piece: Piece, center: Pos2, size: f32) {
        let ids = [
            ["w0", "w1", "w2", "w3", "w4", "w5"],
            ["b0", "b1", "b2", "b3", "b4", "b5"],
        ];
        let key = ids[side.to_index()][piece.to_index()];
        self.image(
            p,
            key,
            center + vec2(0., size * 0.03),
            size,
            Color32::from_black_alpha(48),
        );
        self.image(p, key, center, size, Color32::WHITE);
    }
    fn button(&self, ui: &mut Ui, r: Rect, icon: &str, text: &str, enabled: bool) -> bool {
        let resp = enabled.then(|| hit(ui, r, if text.is_empty() { icon } else { text }));
        let primary = icon == "plus" && !text.is_empty();
        let hover = resp.as_ref().is_some_and(Response::hovered);
        let bg = match (primary, hover) {
            (true, true) => rgb(251, 205, 138),
            (true, false) => GOLD,
            (false, true) => EDGE,
            _ => BTN,
        };
        let fg = if !enabled {
            rgb(146, 143, 137)
        } else if primary {
            BG
        } else {
            TEXT
        };
        ui.painter().rect_filled(r, 5, bg);
        let offset = match icon {
            "plus" if primary => 42.,
            "flag" => 27.,
            "undo" => 24.,
            "flip" => 19.,
            _ => 0.,
        };
        self.image(ui.painter(), icon, r.center() - vec2(offset, 0.), 19., fg);
        if !text.is_empty() {
            label(
                ui.painter(),
                r.center() + vec2(12., 0.),
                MID,
                text,
                if primary { 16. } else { 15. },
                fg,
                true,
            );
        }
        resp.is_some_and(|res| res.clicked())
    }
}

impl App {
    pub(super) fn draw(&mut self, ctx: &Context) {
        if self.promotion.is_none() && !self.confirm_resign {
            let position = self.position();
            if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
                self.seek(position.saturating_sub(1));
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                self.seek(position + 1);
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.seek(self.game.history.len());
            }
        }

        CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ctx, |ui| {
                let screen = ui.max_rect();
                let (w, h) = (screen.width(), screen.height());
                let narrow = w < 800.;
                let header = if narrow { 52. } else { 60. };
                let row = if narrow { 48. } else { 58. };
                let size = if narrow {
                    (w - 16.).min(620.)
                } else {
                    (w - 398.).min(h - 204.).clamp(416., 768.)
                }
                .floor();
                let total_w = if narrow { size } else { size + 366. };
                let x = ((w - total_w) / 2.).round();
                let cy = header / 2.;
                let p = ui.painter().clone();
                p.rect_filled(rect(0., 0., w, header), 0, rgb(30, 29, 27));
                self.art
                    .image(&p, "logo", pos2(x + 15., cy), 34., Color32::WHITE);
                label(&p, pos2(x + 38., cy), LEFT, "Schess", 25., TEXT, true);
                let link = rect(x + total_w - 76., cy - 17., 76., 34.);
                let repo = hit(ui, link, "source");
                let tint = if repo.hovered() { GOLD } else { DIM };
                label(
                    &p,
                    link.left_center() + vec2(4., 0.),
                    LEFT,
                    "GitHub",
                    15.,
                    tint,
                    true,
                );
                self.art
                    .image(&p, "link", link.right_center() - vec2(9., 0.), 16., tint);
                if repo.clicked() {
                    ctx.open_url(OpenUrl::new_tab("https://github.com/Shimijp/schess-web"));
                }
                let divider = link.left() - if narrow { 9. } else { 20. };
                p.vline(divider, cy - 10. ..=cy + 10., Stroke::new(1_f32, EDGE));
                let step = if narrow { 29. } else { 34. };
                let start = divider - step * 3.;
                if !narrow {
                    label(&p, pos2(start - 12., cy), RIGHT, "Board", 14., DIM, true);
                }
                for (i, (light, dark, name)) in THEMES.into_iter().enumerate() {
                    let c = pos2(start + (i as f32 + 0.4) * step, cy);
                    let res = hit(ui, Rect::from_center_size(c, vec2(step, 34.)), name)
                        .on_hover_text(name);
                    if res.clicked() {
                        self.theme = i;
                    }
                    let tile = Rect::from_center_size(c, Vec2::splat(18.));
                    p.rect_filled(tile, 1, light);
                    p.rect_filled(
                        Rect::from_min_max(
                            tile.left_bottom() - vec2(0., 9.),
                            tile.center() + vec2(0., 9.),
                        ),
                        0,
                        dark,
                    );
                    p.rect_filled(
                        Rect::from_min_max(tile.center_top(), tile.right_center()),
                        0,
                        dark,
                    );
                    if self.theme == i || res.hovered() {
                        p.rect_stroke(
                            tile.expand(3.),
                            4,
                            Stroke::new(1.5_f32, if self.theme == i { GOLD } else { DIM }),
                            StrokeKind::Inside,
                        );
                    }
                }
                ui.add_space(header);
                ScrollArea::vertical()
                    .id_salt("layout")
                    .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        let gap = if narrow {
                            0.
                        } else {
                            ((h - header - size - 2. * row) * 0.42).clamp(4., 64.)
                        };
                        let top = ui.cursor().min.y + gap;
                        let board = rect(x, top + row, size, size);
                        let sidebar = if narrow {
                            rect(x, board.bottom() + row + 6., size, 468.)
                        } else {
                            rect(board.right() + 26., board.top(), 340., size)
                        };
                        ui.set_min_height(
                            board.bottom().max(sidebar.bottom()) - ui.cursor().min.y
                                + if narrow { 16. } else { row + 8. },
                        );
                        self.player(ui, rect(x, top, size, row), self.flipped);
                        self.board_ui(ui, board);
                        self.player(ui, rect(x, board.bottom(), size, row), !self.flipped);
                        self.settings(ui, sidebar);
                    });
            });
        if self.confirm_resign {
            self.resign_dialog(ctx);
        }
    }

    fn resign_dialog(&mut self, ctx: &Context) {
        let dialog = Modal::new(Id::new("resign"))
            .frame(Frame::NONE.fill(PANEL).corner_radius(9).inner_margin(18))
            .show(ctx, |ui| {
                let (area, _) = ui.allocate_exact_size(vec2(258., 112.), Sense::hover());
                let center = area.center_top();
                label(
                    ui.painter(),
                    center + vec2(0., 12.),
                    MID,
                    "Resign game?",
                    21.,
                    TEXT,
                    true,
                );
                label(
                    ui.painter(),
                    center + vec2(0., 43.),
                    MID,
                    "Schess will win this game.",
                    15.,
                    DIM,
                    false,
                );
                let mut confirm = false;
                for (i, text) in ["Cancel", "Resign"].into_iter().enumerate() {
                    let r = rect(
                        area.left() + i as f32 * 134.,
                        area.bottom() - 40.,
                        124.,
                        40.,
                    );
                    let res = hit(ui, r, text);
                    let fill = match (i, res.hovered()) {
                        (0, true) => EDGE,
                        (0, false) => BTN,
                        (_, true) => rgb(202, 85, 68),
                        _ => rgb(177, 65, 51),
                    };
                    ui.painter().rect_filled(r, 5, fill);
                    label(ui.painter(), r.center(), MID, text, 15., TEXT, true);
                    if res.clicked() {
                        confirm = i == 1;
                        ui.close();
                    }
                }
                confirm
            });
        if dialog.inner {
            self.cancel();
            self.game.resign();
        } else if dialog.should_close() {
            self.confirm_resign = false;
            ctx.request_repaint();
        }
    }

    fn position(&self) -> usize {
        self.review.unwrap_or(self.game.history.len())
    }

    fn seek(&mut self, ply: usize) {
        if self.promotion.is_none() {
            self.review = (ply < self.game.history.len()).then_some(ply);
            self.selected = None;
        }
    }

    fn displayed_board(&self) -> &chess::Board {
        self.game
            .history
            .get(self.position())
            .map_or(&self.game.board, |ply| &ply.before)
    }

    fn player(&mut self, ui: &mut Ui, r: Rect, white: bool) {
        let side = if white { Color::White } else { Color::Black };
        let human = side == self.human;
        let center = r.left_center() + vec2(18., 0.);
        let p = ui.painter().clone();
        let board = self.displayed_board();
        let active = board.side_to_move() == side;
        let tile = Rect::from_center_size(center, Vec2::splat(36.));
        p.rect_filled(
            tile,
            5,
            if white {
                rgb(104, 98, 90)
            } else {
                rgb(209, 193, 173)
            },
        );
        self.art.piece(
            &p,
            side,
            if human { Piece::Pawn } else { Piece::Knight },
            center,
            32.,
        );
        let origin = center + vec2(29., 0.);
        label(
            &p,
            origin,
            LEFT,
            if human { "You" } else { "Schess" },
            18.,
            TEXT,
            true,
        );
        let mut left = origin.x + if human { 38. } else { 60. };
        if !human && r.width() > 420. {
            label(
                &p,
                pos2(left, center.y),
                LEFT,
                format!("Depth {}", self.depth),
                14.,
                DIM,
                false,
            );
            left += 65.;
        }
        // Group the captured men by type so equal captures take less space.
        let mut captured = Vec::new();
        for ply in &self.game.history[..self.position()] {
            if ply.before.side_to_move() != side {
                continue;
            }
            let (a, b) = (ply.mv.get_source(), ply.mv.get_dest());
            if let Some(piece) = ply.before.piece_on(b) {
                captured.push(piece);
            } else if ply.before.piece_on(a) == Some(Piece::Pawn) && a.get_file() != b.get_file() {
                captured.push(Piece::Pawn);
            }
        }
        captured.sort_by_key(|piece| piece.to_index());
        let room = r.right() - left - 114.;
        if room > 0. && !captured.is_empty() && self.game.result.is_none() {
            let spacing = (room / captured.len() as f32).min(16.);
            for (i, piece) in captured.into_iter().enumerate() {
                let pos = pos2(left + 10. + spacing * i as f32, center.y);
                if white {
                    p.circle_filled(pos, 10., rgb(189, 177, 158));
                }
                self.art.piece(&p, !side, piece, pos, 21.);
            }
        }
        if self.review.is_some() {
            if human {
                let live = rect(r.right() - 108., center.y - 17., 108., 34.);
                let res = hit(ui, live, "resume");
                p.rect_filled(live, 5, if res.hovered() { EDGE } else { BTN });
                label(&p, live.center(), MID, "Back to live", 14., GOLD, true);
                if res.clicked() {
                    self.seek(self.game.history.len());
                }
            }
        } else if let Some(result) = self.game.result {
            if human {
                label(&p, r.right_center(), RIGHT, result, 14., GOLD, true);
            }
        } else if active {
            let check = *board.checkers() != EMPTY;
            let (status, color) = if self.failed {
                ("Retry engine", rgb(255, 159, 126))
            } else if !human {
                ("Thinking...", GOLD)
            } else if check {
                ("In check", rgb(255, 159, 126))
            } else {
                ("Your move", rgb(175, 211, 125))
            };
            let badge = rect(r.right() - 106., center.y - 16., 106., 32.);
            p.circle_filled(badge.left_center() + vec2(13., 0.), 4., color);
            label(
                &p,
                badge.right_center() - vec2(2., 0.),
                RIGHT,
                status,
                15.,
                color,
                true,
            );
            if self.failed && hit(ui, badge, "retry").clicked() {
                self.cancel();
            }
        }
    }

    fn board_ui(&mut self, ui: &mut Ui, r: Rect) {
        let s = r.width() / 8.;
        let response = ui.interact(r, ui.make_persistent_id("board"), Sense::click_and_drag());
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let flipped = self.flipped;
        let square = |i: usize| {
            let index = if flipped { i ^ 7 } else { i ^ 56 };
            Square::make_square(Rank::from_index(index / 8), File::from_index(index % 8))
        };
        let hovered = pointer.filter(|p| r.contains(*p)).map(|p| {
            let v = (p - r.min) / s;
            square((v.y as usize).min(7) * 8 + (v.x as usize).min(7))
        });
        let can_move = self.review.is_none()
            && self.game.result.is_none()
            && self.game.board.side_to_move() == self.human
            && self.promotion.is_none();
        if can_move {
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.drag_started() {
                if let Some(origin) = ui.input(|i| i.pointer.press_origin()) {
                    let v = (origin - r.min) / s;
                    let from = square((v.y as usize).min(7) * 8 + (v.x as usize).min(7));
                    if self.game.board.color_on(from) == Some(self.human) {
                        self.selected = Some(from);
                    }
                }
            }
            if response.clicked() || response.drag_stopped() {
                if let Some(sq) = hovered {
                    self.choose(sq);
                }
                ui.ctx().request_repaint();
            }
        }
        let p = ui.painter().clone();
        let board = self.displayed_board();
        let (light_square, dark_square, _) = THEMES[self.theme];
        let legal: Vec<_> = MoveGen::new_legal(board)
            .filter(|m| Some(m.get_source()) == self.selected)
            .map(|m| m.get_dest())
            .collect();
        let last = self.game.history[..self.position()].last().map(|p| p.mv);
        let drag = response.dragged() && self.selected.is_some();
        for i in 0..64 {
            let sq = square(i);
            let (x, y) = (i % 8, i / 8);
            let cell = rect(r.left() + x as f32 * s, r.top() + y as f32 * s, s, s);
            let light = (x + y) % 2 == 0;
            let in_check =
                *board.checkers() != EMPTY && board.king_square(board.side_to_move()) == sq;
            let fill = if in_check {
                rgb(224, 126, 102)
            } else if self.selected == Some(sq) {
                rgb(216, 202, 99)
            } else if last.is_some_and(|m| m.get_source() == sq || m.get_dest() == sq) {
                if light {
                    rgb(246, 234, 134)
                } else {
                    rgb(196, 186, 86)
                }
            } else if light {
                light_square
            } else {
                dark_square
            };
            p.rect_filled(cell, 0, fill);
            let ink = if light {
                dark_square.gamma_multiply(0.86)
            } else {
                light_square
            };
            let coord = (s * 0.17).clamp(9., 14.);
            if x == 0 {
                label(
                    &p,
                    cell.left_top() + vec2(3., 1.),
                    Align2::LEFT_TOP,
                    sq.get_rank().to_index() + 1,
                    coord,
                    ink,
                    true,
                );
            }
            if y == 7 {
                label(
                    &p,
                    cell.right_bottom() - vec2(1.5, 0.),
                    Align2::RIGHT_BOTTOM,
                    (b'a' + sq.get_file().to_index() as u8) as char,
                    coord,
                    ink,
                    true,
                );
            }
            if let Some(piece) = board.piece_on(sq) {
                if !(drag && self.selected == Some(sq)) {
                    self.art.piece(
                        &p,
                        board.color_on(sq).unwrap(),
                        piece,
                        cell.center(),
                        s * if s < 56. { 0.89 } else { 0.94 },
                    );
                }
            }
            if legal.contains(&sq) {
                let dot = Color32::from_black_alpha(70);
                if board.piece_on(sq).is_some() {
                    p.circle_stroke(cell.center(), s * 0.43, Stroke::new(s * 0.07, dot));
                } else {
                    p.circle_filled(cell.center(), s * 0.13, dot);
                }
            }
        }
        if drag {
            if let (Some(pos), Some(piece)) =
                (pointer, self.selected.and_then(|sq| board.piece_on(sq)))
            {
                self.art.piece(&p, self.human, piece, pos, s);
            }
        }
        if let Some((from, to)) = self.promotion {
            p.rect_filled(r, 9, Color32::from_black_alpha(140));
            let width = (s * 1.2).min(82.);
            let popup = Rect::from_center_size(r.center(), vec2(width * 4. + 24., width + 64.));
            card(&p, popup);
            label(
                &p,
                popup.center_top() + vec2(0., 25.),
                MID,
                "Promote pawn",
                18.,
                TEXT,
                true,
            );
            for (index, piece) in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight]
                .into_iter()
                .enumerate()
            {
                let area = rect(
                    popup.left() + 12. + index as f32 * width,
                    popup.top() + 48.,
                    width,
                    width,
                );
                let btn = hit(ui, area, &format!("promo{index}"));
                p.rect_filled(
                    area.shrink(2.),
                    8,
                    if btn.hovered() { GOLD } else { dark_square },
                );
                self.art
                    .piece(&p, self.human, piece, area.center(), width * 0.86);
                if btn.clicked() {
                    self.game.play(ChessMove::new(from, to, Some(piece)));
                    self.selected = None;
                    self.promotion = None;
                }
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                self.promotion = None;
                self.selected = None;
            }
        }
    }

    fn settings(&mut self, ui: &mut Ui, area: Rect) {
        let p = ui.painter().clone();
        let x = area.left() + 18.;
        let y = area.top();
        let w = area.width() - 36.;
        card(&p, area);
        self.art
            .image(&p, "chip", pos2(x + 11., y + 29.), 23., GOLD);
        label(
            &p,
            pos2(x + 33., y + 29.),
            LEFT,
            "Play computer",
            21.,
            TEXT,
            true,
        );
        p.hline(area.x_range(), y + 56., Stroke::new(1_f32, EDGE));
        let options = (w - 90.).min(190.);
        let left = x + w - options;
        label(&p, pos2(x, y + 93.), LEFT, "Play as", 15., TEXT, true);
        for (index, side) in [Color::White, Color::Black].into_iter().enumerate() {
            let name = if index == 0 { "White" } else { "Black" };
            let width = (options - 6.) / 2.;
            let button = rect(left + index as f32 * (width + 6.), y + 74., width, 38.);
            let res = hit(ui, button, name);
            if res.clicked() {
                self.next_color = side;
            }
            let selected = self.next_color == side;
            p.rect_filled(
                button,
                5,
                if selected {
                    rgb(96, 79, 58)
                } else if res.hovered() {
                    EDGE
                } else {
                    BTN
                },
            );
            if selected {
                p.rect_stroke(button, 5, Stroke::new(1.5_f32, GOLD), StrokeKind::Inside);
            }
            self.art
                .piece(&p, side, Piece::King, button.center() - vec2(21., 0.), 23.);
            label(
                &p,
                button.center() + vec2(13., 0.),
                MID,
                name,
                14.,
                TEXT,
                true,
            );
        }
        label(&p, pos2(x, y + 143.), LEFT, "Depth", 15., TEXT, true);
        for depth in 1..=5 {
            let width = (options - 16.) / 5.;
            let button = rect(
                left + (depth - 1) as f32 * (width + 4.),
                y + 126.,
                width,
                34.,
            );
            let res = hit(ui, button, &format!("depth{depth}"));
            if res.clicked() {
                self.depth = depth;
            }
            let selected = self.depth == depth;
            p.rect_filled(
                button,
                5,
                if selected {
                    GOLD
                } else if res.hovered() {
                    EDGE
                } else {
                    BTN
                },
            );
            label(
                &p,
                button.center(),
                MID,
                depth,
                16.,
                if selected { BG } else { TEXT },
                true,
            );
        }
        label(
            &p,
            pos2(x, y + 182.),
            LEFT,
            "Quiescence search",
            14.,
            DIM,
            false,
        );
        label(
            &p,
            pos2(x + w, y + 182.),
            RIGHT,
            format!("Up to {} plies", schess::negamax::QS_MAX_DEPTH),
            14.,
            DIM,
            true,
        );
        let resign_width = (w * 0.38).max(100.);
        if self.art.button(
            ui,
            rect(x + w - resign_width, y + 205., resign_width, 42.),
            "flag",
            "Resign",
            self.game.result.is_none() && self.review.is_none(),
        ) {
            self.confirm_resign = true;
        }
        if self.art.button(
            ui,
            rect(x, y + 205., w - resign_width - 8., 42.),
            "plus",
            "New game",
            true,
        ) {
            self.cancel();
            self.game = Game::default();
            self.human = self.next_color;
            self.flipped = self.human == Color::Black;
            ui.ctx().request_repaint();
        }
        let title = rect(area.left() + 1., y + 265., area.width() - 2., 42.);
        p.rect_filled(title, 0, BG);
        self.art
            .image(&p, "list", pos2(x + 9., title.center().y), 19., DIM);
        label(
            &p,
            pos2(x + 29., title.center().y),
            LEFT,
            "Moves",
            16.,
            TEXT,
            true,
        );
        let end = self.game.history.len();
        let pos = self.position();
        for (index, (icon, to)) in [
            ("first", 0),
            ("back", pos.saturating_sub(1)),
            ("forward", (pos + 1).min(end)),
            ("last", end),
        ]
        .into_iter()
        .enumerate()
        {
            let btn = rect(
                x + w - 137. + index as f32 * 36.,
                title.top() + 4.,
                34.,
                34.,
            );
            let active = pos != to && self.promotion.is_none();
            if active {
                let r = hit(ui, btn, icon);
                if r.hovered() {
                    p.rect_filled(btn, 4, EDGE);
                }
                if r.clicked() {
                    self.seek(to);
                }
            }
            self.art.image(
                &p,
                icon,
                btn.center(),
                18.,
                if active { TEXT } else { rgb(124, 120, 112) },
            );
        }
        let moves = rect(x - 8., title.bottom() + 5., w + 16., area.height() - 382.);
        if end == 0 {
            label(
                &p,
                moves.center(),
                MID,
                if let Some(result) = self.game.result {
                    result
                } else if self.reply_after.is_some() {
                    "Waiting for Schess..."
                } else {
                    "Make a move to begin"
                },
                15.,
                DIM,
                false,
            );
        } else {
            let mut jump = None;
            ui.scope_builder(UiBuilder::new().max_rect(moves), |ui| {
                ScrollArea::vertical()
                    .id_salt("history")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        let width = moves.width() - 10.;
                        for (index, pair) in self.game.history.chunks(2).enumerate() {
                            let (row, _) = ui.allocate_exact_size(vec2(width, 32.), Sense::hover());
                            let p = ui.painter().clone();
                            if index % 2 == 0 {
                                p.rect_filled(row, 3, rgb(56, 55, 52));
                            }
                            label(
                                &p,
                                row.left_center() + vec2(12., 0.),
                                LEFT,
                                format!("{}.", index + 1),
                                14.,
                                DIM,
                                false,
                            );
                            for (i, ply) in pair.iter().enumerate() {
                                let n = 2 * index + i + 1;
                                let col = (width - 52.) / 2.;
                                let cell =
                                    rect(row.left() + 50. + i as f32 * col, row.top(), col, 32.);
                                let res = hit(ui, cell, &format!("ply{n}"));
                                if res.clicked() {
                                    jump = Some(n);
                                }
                                if n == pos || res.hovered() {
                                    p.rect_filled(
                                        cell.shrink(1.),
                                        4,
                                        if n == pos { rgb(93, 76, 55) } else { EDGE },
                                    );
                                }
                                label(
                                    &p,
                                    cell.left_center() + vec2(14., 0.),
                                    LEFT,
                                    &ply.notation,
                                    16.,
                                    if n == pos { GOLD } else { TEXT },
                                    true,
                                );
                            }
                        }
                    });
            });
            if let Some(n) = jump {
                self.seek(n);
            }
        }
        let bottom = area.bottom() - 53.;
        p.hline(area.x_range(), bottom - 14., Stroke::new(1_f32, EDGE));
        let can_undo = self.review.is_none() && self.game.can_undo(self.human);
        if self.art.button(
            ui,
            rect(x, bottom, w / 2. - 5., 38.),
            "undo",
            "Undo",
            can_undo,
        ) {
            self.cancel();
            self.game.undo(self.human);
        }
        if self.art.button(
            ui,
            rect(x + w / 2. + 5., bottom, w / 2. - 5., 38.),
            "flip",
            "Flip",
            true,
        ) {
            self.flipped = !self.flipped;
        }
    }
}
