use super::*;
use chess::{EMPTY, File, MoveGen, Rank};
use std::collections::HashMap;

const BG: Color32 = rgb(20, 25, 23);
const PANEL: Color32 = rgb(30, 37, 34);
const EDGE: Color32 = rgb(51, 62, 57);
const BTN: Color32 = rgb(43, 53, 48);
const MINT: Color32 = rgb(165, 225, 181);
const TEXT: Color32 = rgb(242, 245, 239);
const DIM: Color32 = rgb(164, 178, 169);
const LIGHT: Color32 = rgb(235, 232, 207);
const DARK: Color32 = rgb(112, 149, 125);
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
    p.rect(r, 16, PANEL, Stroke::new(1_f32, EDGE), StrokeKind::Inside);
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
            64, "plus", "minus", "chip", "user", "flip", "undo", "list", "code", "link", "tune"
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
            (true, true) => rgb(185, 241, 197),
            (true, false) => MINT,
            (false, true) => EDGE,
            _ => BTN,
        };
        let fg = if !enabled {
            rgb(119, 132, 124)
        } else if primary {
            BG
        } else {
            TEXT
        };
        ui.painter().rect_filled(r, 9, bg);
        let offset = match icon {
            "plus" if primary => 42.,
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
        CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ctx, |ui| {
                let screen = ui.max_rect();
                let w = screen.width();
                let h = screen.height();
                let narrow = w < 790.;
                let header = if narrow { 58. } else { 76. };
                let size = if narrow {
                    (w - 24.).min(560.)
                } else {
                    (w - 404.).min(h - 232.).clamp(396., 680.)
                }
                .floor();
                let total_w = if narrow { size } else { size + 352. };
                let x = ((w - total_w) / 2.).round();
                let cy = header / 2.;
                let p = ui.painter().clone();
                self.art
                    .image(&p, "logo", pos2(x + 17., cy), 38., Color32::WHITE);
                label(&p, pos2(x + 45., cy), LEFT, "Schess", 28., TEXT, true);
                let link = rect(x + total_w - 126., cy - 18., 126., 36.);
                let repo = hit(ui, link, "source");
                let tint = if repo.hovered() { MINT } else { DIM };
                self.art
                    .image(&p, "code", link.left_center() + vec2(13., 0.), 19., tint);
                label(
                    &p,
                    link.center() + vec2(1., 0.),
                    MID,
                    "GitHub",
                    15.,
                    tint,
                    true,
                );
                self.art
                    .image(&p, "link", link.right_center() - vec2(14., 0.), 16., tint);
                if repo.clicked() {
                    ctx.open_url(OpenUrl::new_tab("https://github.com/Shimijp/schess-web"));
                }
                p.hline(screen.x_range(), header - 1., Stroke::new(1_f32, EDGE));
                ui.add_space(header);
                ScrollArea::vertical()
                    .id_salt("layout")
                    .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        let row = if narrow { 50. } else { 60. };
                        let gap = if narrow {
                            4.
                        } else {
                            ((h - header - size - 2. * row) * 0.38).clamp(6., 46.)
                        };
                        let top = ui.cursor().min.y + gap;
                        let board = rect(x, top + row, size, size);
                        let sidebar = if narrow {
                            rect(x, board.bottom() + row + 12., size, 494.)
                        } else {
                            rect(board.right() + 32., top + 8., 320., size + 2. * row - 16.)
                        };
                        ui.set_min_height(sidebar.bottom() - ui.cursor().min.y + 20.);
                        self.player(ui, rect(x, top, size, row), self.flipped);
                        self.board_ui(ui, board);
                        self.player(ui, rect(x, board.bottom(), size, row), !self.flipped);
                        self.settings(ui, sidebar);
                    });
            });
    }

    fn player(&mut self, ui: &mut Ui, r: Rect, white: bool) {
        let side = if white { Color::White } else { Color::Black };
        let human = side == self.human;
        let active = self.game.board.side_to_move() == side;
        let center = r.left_center() + vec2(17., 0.);
        let p = ui.painter().clone();
        p.rect_filled(
            Rect::from_center_size(center, Vec2::splat(34.)),
            10,
            if human { BTN } else { rgb(39, 64, 49) },
        );
        self.art.image(
            &p,
            if human { "user" } else { "chip" },
            center,
            20.,
            if human { TEXT } else { MINT },
        );
        label(
            &p,
            center + vec2(29., 0.),
            LEFT,
            if human { "You" } else { "Schess" },
            17.,
            TEXT,
            true,
        );
        let dx = if human { 73. } else { 94. };
        p.circle(
            center + vec2(dx, 0.),
            6.,
            if white { TEXT } else { rgb(13, 16, 14) },
            Stroke::new(1_f32, DIM),
        );
        if r.width() > 405. {
            label(
                &p,
                center + vec2(dx + 13., 0.),
                LEFT,
                if white { "White" } else { "Black" },
                14.,
                DIM,
                false,
            );
        }
        if let Some(result) = self.game.result {
            if human {
                label(&p, r.right_center(), RIGHT, result, 14., MINT, true);
            }
        } else if active {
            let check = *self.game.board.checkers() != EMPTY;
            let status = if self.failed {
                "Retry engine"
            } else if !human {
                "Thinking…"
            } else if check {
                "In check"
            } else {
                "Your turn"
            };
            let c = if check || self.failed {
                rgb(255, 175, 140)
            } else {
                MINT
            };
            let badge = Rect::from_center_size(r.right_center() - vec2(54., 0.), vec2(108., 30.));
            p.rect_filled(badge, 15, c.linear_multiply(0.10));
            let dot = badge.left_center() + vec2(16., 0.);
            p.circle_filled(dot, 3.5, c);
            label(&p, badge.center() + vec2(7., 0.), MID, status, 14., c, true);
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
        let can_move = self.game.result.is_none()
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
        let board = &self.game.board;
        let legal: Vec<_> = MoveGen::new_legal(board)
            .filter(|m| Some(m.get_source()) == self.selected)
            .map(|m| m.get_dest())
            .collect();
        let last = self.game.history.last().map(|p| p.mv);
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
                    rgb(229, 230, 147)
                } else {
                    rgb(177, 195, 108)
                }
            } else if light {
                LIGHT
            } else {
                DARK
            };
            let corners = CornerRadius {
                nw: if i == 0 { 9 } else { 0 },
                ne: if i == 7 { 9 } else { 0 },
                sw: if i == 56 { 9 } else { 0 },
                se: if i == 63 { 9 } else { 0 },
            };
            p.rect_filled(cell, corners, fill);
            let ink = if light { rgb(77, 116, 92) } else { LIGHT };
            let coord = (s * 0.18).clamp(9., 14.);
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
                    cell.right_bottom() - vec2(3., 1.),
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
                        s * 0.94,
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
                p.rect_filled(area.shrink(2.), 8, if btn.hovered() { MINT } else { DARK });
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
        let x = area.left() + 22.;
        let y = area.top();
        let w = area.width() - 44.;
        card(&p, rect(area.left(), y, area.width(), 276.));
        self.art
            .image(&p, "tune", pos2(x + 10., y + 32.), 21., MINT);
        label(
            &p,
            pos2(x + 31., y + 32.),
            LEFT,
            "Game settings",
            20.,
            TEXT,
            true,
        );
        label(&p, pos2(x, y + 78.), LEFT, "Play as", 15., DIM, true);
        let sides = rect(x, y + 97., w, 46.);
        p.rect_filled(sides, 10, BG);
        for (i, side) in [Color::White, Color::Black].into_iter().enumerate() {
            let white = i == 0;
            let area = rect(x + i as f32 * w / 2., y + 97., w / 2., 46.).shrink(4.);
            let res = hit(ui, area, if white { "White" } else { "Black" });
            if res.clicked() {
                self.next_color = side;
            }
            if self.next_color == side || res.hovered() {
                p.rect_filled(area, 7, if self.next_color == side { EDGE } else { BTN });
            }
            p.circle(
                area.center() - vec2(25., 0.),
                7.,
                if white { TEXT } else { BG },
                Stroke::new(1_f32, DIM),
            );
            label(
                &p,
                area.center() + vec2(11., 0.),
                MID,
                if white { "White" } else { "Black" },
                15.,
                if side == self.next_color { TEXT } else { DIM },
                true,
            );
        }
        label(&p, pos2(x, y + 178.), LEFT, "Search depth", 15., DIM, true);
        if self.art.button(
            ui,
            rect(x + w - 119., y + 161., 34., 34.),
            "minus",
            "",
            self.depth > 1,
        ) {
            self.depth -= 1;
        }
        if self.art.button(
            ui,
            rect(x + w - 34., y + 161., 34., 34.),
            "plus",
            "",
            self.depth < 5,
        ) {
            self.depth += 1;
        }
        label(
            &p,
            pos2(x + w - 59.5, y + 178.),
            MID,
            self.depth,
            18.,
            TEXT,
            true,
        );
        if self
            .art
            .button(ui, rect(x, y + 211., w, 44.), "plus", "New game", true)
        {
            self.cancel();
            self.game = Game::default();
            self.human = self.next_color;
            self.flipped = self.human == Color::Black;
            ui.ctx().request_repaint();
        }

        let history = rect(area.left(), y + 294., area.width(), area.height() - 294.);
        card(&p, history);
        let top = history.top();
        self.art
            .image(&p, "list", pos2(x + 10., top + 32.), 21., MINT);
        label(
            &p,
            pos2(x + 31., top + 32.),
            LEFT,
            "Move history",
            20.,
            TEXT,
            true,
        );
        p.hline(x..=x + w, top + 60., Stroke::new(1_f32, EDGE));
        let moves = rect(x, top + 68., w, history.height() - 144.);
        if self.game.history.is_empty() {
            if moves.height() > 90. {
                self.art.piece(
                    &p,
                    Color::Black,
                    Piece::Pawn,
                    moves.center() + vec2(12., -16.),
                    41.,
                );
                self.art.piece(
                    &p,
                    Color::White,
                    Piece::Pawn,
                    moves.center() + vec2(-12., -12.),
                    41.,
                );
            }
            label(
                &p,
                moves.center() + vec2(0., if moves.height() > 90. { 23. } else { 0. }),
                MID,
                "No moves yet",
                15.,
                DIM,
                false,
            );
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(moves), |ui| {
                ScrollArea::vertical()
                    .id_salt("history")
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.;
                        for (index, pair) in self.game.history.chunks(2).enumerate() {
                            let (row, _) =
                                ui.allocate_exact_size(vec2(w - 10., 32.), Sense::hover());
                            let p = ui.painter();
                            if index % 2 == 0 {
                                p.rect_filled(row, 5, BTN);
                            }
                            label(
                                p,
                                row.left_center() + vec2(12., 0.),
                                LEFT,
                                format!("{}.", index + 1),
                                14.,
                                DIM,
                                false,
                            );
                            for (i, ply) in pair.iter().enumerate() {
                                label(
                                    p,
                                    row.left_center() + vec2(w * (0.23 + i as f32 * 0.38), 0.),
                                    LEFT,
                                    &ply.notation,
                                    15.,
                                    if 2 * index + i + 1 == self.game.history.len() {
                                        MINT
                                    } else {
                                        TEXT
                                    },
                                    true,
                                );
                            }
                        }
                    });
            });
        }
        let bottom = area.bottom() - 60.;
        let can_undo = self
            .game
            .history
            .iter()
            .any(|ply| ply.before.side_to_move() == self.human);
        if self.art.button(
            ui,
            rect(x, bottom, w / 2. - 5., 40.),
            "undo",
            "Undo",
            can_undo,
        ) {
            self.cancel();
            self.game.undo(self.human);
        }
        if self.art.button(
            ui,
            rect(x + w / 2. + 5., bottom, w / 2. - 5., 40.),
            "flip",
            "Flip",
            true,
        ) {
            self.flipped = !self.flipped;
        }
    }
}
