//! Animate changes between the last displayed position and the current one.
//! All coordinates stay in board space, including during resize and scrolling.
use chess::{ALL_SQUARES, Board, Color, Piece, Square};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Man(pub Color, pub Piece);

#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub from: Square,
    pub to: Square,
    pub before: Option<Man>,
    pub after: Option<Man>,
}

#[derive(Default)]
pub struct Motion {
    position: Board,
    started: f64,
    duration: f64,
    pub sprites: Vec<Sprite>,
    pub drop_point: Option<(Square, [f32; 2])>,
}

fn man(board: &Board, sq: Square) -> Option<Man> {
    Some(Man(board.color_on(sq)?, board.piece_on(sq)?))
}

impl Motion {
    pub fn reset(&mut self, board: Board) {
        self.position = board;
        self.sprites.clear();
        self.drop_point = None;
    }

    pub fn update(
        &mut self,
        board: Board,
        now: f64,
        drop_point: Option<(Square, [f32; 2])>,
    ) -> f32 {
        if self.position != board {
            self.sprites.clear();
            let mut removed = Vec::new();
            let mut added = Vec::new();
            for sq in ALL_SQUARES {
                let a = man(&self.position, sq);
                let b = man(&board, sq);
                if a == b {
                    continue;
                }
                if let Some(m) = a {
                    removed.push((sq, m));
                }
                if let Some(m) = b {
                    added.push((sq, m));
                }
            }
            // A single move, castle or takeback can move two pieces. Fade
            // larger history jumps instead of guessing which pieces moved.
            let slide = removed.len().max(added.len()) <= 4;
            let mut longest = 0.0_f64;
            for (to, after) in added {
                let source = removed.iter().position(|&(_, m)| m == after).or_else(|| {
                    removed.iter().position(|&(from, m)| {
                        let promotion = (m.1 == Piece::Pawn
                            && matches!(to.get_rank().to_index(), 0 | 7))
                            || (after.1 == Piece::Pawn
                                && matches!(from.get_rank().to_index(), 0 | 7));
                        promotion && m.0 == after.0
                    })
                });
                let (from, before) = if let Some(i) = source.filter(|_| slide) {
                    let (from, m) = removed.swap_remove(i);
                    let dx = from
                        .get_file()
                        .to_index()
                        .abs_diff(to.get_file().to_index());
                    let dy = from
                        .get_rank()
                        .to_index()
                        .abs_diff(to.get_rank().to_index());
                    longest = longest.max((dx as f64).hypot(dy as f64));
                    (from, Some(m))
                } else {
                    (to, None)
                };
                self.sprites.push(Sprite {
                    from,
                    to,
                    before,
                    after: Some(after),
                });
            }
            for (sq, m) in removed {
                self.sprites.push(Sprite {
                    from: sq,
                    to: sq,
                    before: Some(m),
                    after: None,
                });
            }
            self.position = board;
            self.started = now;
            self.drop_point = drop_point;
            self.duration = if drop_point.is_some() {
                0.115
            } else {
                0.205 + 0.017 * longest.min(7.)
            };
        } else if let Some((origin, _)) = drop_point {
            // An illegal or cancelled drop returns gently to its original square.
            self.reset(board);
            if let Some(piece) = man(&board, origin) {
                self.sprites.push(Sprite {
                    from: origin,
                    to: origin,
                    before: Some(piece),
                    after: Some(piece),
                });
                self.drop_point = drop_point;
                self.started = now;
                self.duration = 0.16;
            }
        }
        if self.sprites.is_empty() {
            return 1.;
        }
        let t = ((now - self.started) / self.duration).clamp(0., 1.) as f32;
        if t >= 1. {
            self.sprites.clear();
            self.drop_point = None;
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(fen: &str, m: &str) -> Motion {
        let before: Board = fen.parse().unwrap();
        let mut anim = Motion::default();
        anim.reset(before);
        let after = before.make_move_new(m.parse().unwrap());
        assert_eq!(anim.update(after, 2., None), 0.);
        let t = anim.update(after, 2.1, None);
        assert!(t > 0. && t < 1.);
        anim
    }

    #[test]
    fn castle_moves_both_pieces_and_finishes() {
        let mut motion = check("4k3/8/8/8/8/8/8/4K2R w K - 0 1", "e1g1");
        assert_eq!(motion.sprites.len(), 2);
        assert!(
            motion
                .sprites
                .iter()
                .any(|s| s.from == Square::H1 && s.to == Square::F1)
        );
        assert!(
            motion
                .sprites
                .iter()
                .any(|s| s.from == Square::E1 && s.to == Square::G1)
        );
        assert_eq!(motion.update(motion.position, 3., None), 1.);
        assert!(motion.sprites.is_empty());
    }
    #[test]
    fn reverse_and_cancelled_drop() {
        let start = Board::default();
        let mut motion = Motion::default();
        let after = start.make_move_new("e2e4".parse().unwrap());
        motion.reset(after);
        motion.update(start, 1., None);
        assert_eq!(motion.sprites[0].from, Square::E4);
        assert_eq!(motion.sprites[0].to, Square::E2);
        let release = Some((Square::E2, [0.5, 0.25]));
        motion.update(start, 2., release);
        assert_eq!(motion.drop_point, release);
        assert_eq!(motion.sprites[0].to, Square::E2);
        assert!(motion.update(start, 2.08, None) < 1.);
        assert!(motion.update(start, 2.25, None) == 1.);
    }
    #[test]
    fn capture_and_promotion() {
        let motion = check("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6");
        assert!(
            motion
                .sprites
                .iter()
                .any(|s| s.from == Square::D5 && s.after.is_none())
        );
        let motion = check("7k/P7/8/8/8/8/8/K7 w - - 0 1", "a7a8q");
        assert_eq!(motion.sprites.len(), 1);
        let s = motion.sprites[0];
        assert_eq!(s.before, Some(Man(Color::White, Piece::Pawn)));
        assert_eq!(s.after, Some(Man(Color::White, Piece::Queen)));
    }
}
