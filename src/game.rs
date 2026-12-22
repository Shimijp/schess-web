use super::*;
use chess::{BoardStatus, ChessMove, EMPTY, File, MoveGen, Piece, Square};

pub struct Ply {
    pub before: Board,
    pub mv: ChessMove,
    pub notation: String,
}

#[derive(Default)]
pub struct Game {
    pub board: Board,
    pub history: Vec<Ply>,
    pub result: Option<&'static str>,
}

impl Game {
    pub fn play(&mut self, mv: ChessMove) -> bool {
        if self.result.is_some() || !self.board.legal(mv) {
            return false;
        }
        let before = self.board;
        self.board = before.make_move_new(mv);
        self.history.push(Ply {
            before,
            mv,
            notation: san(&before, mv, &self.board),
        });
        self.result = self.outcome();
        true
    }

    const RESIGNATION: &str = "Schess wins by resignation";

    pub fn resign(&mut self) {
        self.result.get_or_insert(Self::RESIGNATION);
    }

    pub fn can_undo(&self, human: Color) -> bool {
        self.result != Some(Self::RESIGNATION)
            && self
                .history
                .iter()
                .any(|ply| ply.before.side_to_move() == human)
    }

    pub fn undo(&mut self, human: Color) {
        if !self.can_undo(human) {
            return;
        }

        if let Some(index) = self
            .history
            .iter()
            .rposition(|p| p.before.side_to_move() == human)
        {
            self.board = self.history[index].before;
            self.history.truncate(index);
            self.result = None;
        }
    }

    fn outcome(&self) -> Option<&'static str> {
        let board = &self.board;
        match board.status() {
            BoardStatus::Checkmate => {
                return Some(if board.side_to_move() == Color::Black {
                    "White wins by checkmate"
                } else {
                    "Black wins by checkmate"
                });
            }
            BoardStatus::Stalemate => return Some("Draw by stalemate"),
            _ => {}
        }
        if dead_material(board) {
            return Some("Draw by material");
        }
        if self.history.iter().filter(|p| p.before == *board).count() >= 2 {
            return Some("Draw by repetition");
        }
        if self.history.len() >= 100
            && self.history.iter().rev().take(100).all(|p| {
                p.before.piece_on(p.mv.get_source()) != Some(Piece::Pawn)
                    && p.before.piece_on(p.mv.get_dest()).is_none()
            })
        {
            return Some("Draw by 50-move rule");
        }
        None
    }
}

fn dead_material(board: &Board) -> bool {
    use Piece::*;
    if [Pawn, Rook, Queen]
        .iter()
        .any(|&p| *board.pieces(p) != EMPTY)
    {
        return false;
    }
    if board.combined().popcnt() <= 3 {
        return true;
    }
    let bishops = *board.pieces(Bishop);
    let dark = chess::BitBoard(0xaa55aa55aa55aa55);
    *board.pieces(Knight) == EMPTY && (bishops & dark == EMPTY || bishops & !dark == EMPTY)
}

fn letter(p: Piece) -> char {
    ['P', 'N', 'B', 'R', 'Q', 'K'][p.to_index()]
}

fn san(before: &Board, mv: ChessMove, after: &Board) -> String {
    let (a, b) = (mv.get_source(), mv.get_dest());
    let piece = before.piece_on(a).unwrap();
    let castle =
        piece == Piece::King && a.get_file().to_index().abs_diff(b.get_file().to_index()) == 2;
    let mut s = String::new();
    if castle {
        s.push_str(if b.get_file() == File::G {
            "O-O"
        } else {
            "O-O-O"
        });
    } else {
        let capture =
            before.piece_on(b).is_some() || (piece == Piece::Pawn && a.get_file() != b.get_file());
        if piece != Piece::Pawn {
            s.push(letter(piece));
            let others: Vec<Square> = MoveGen::new_legal(before)
                .filter(|m| {
                    m.get_dest() == b
                        && m.get_source() != a
                        && before.piece_on(m.get_source()) == Some(piece)
                })
                .map(|m| m.get_source())
                .collect();
            if !others.is_empty() {
                let file_shared = others.iter().any(|sq| sq.get_file() == a.get_file());
                if !file_shared || others.iter().any(|sq| sq.get_rank() == a.get_rank()) {
                    s.push((b'a' + a.get_file().to_index() as u8) as char);
                }
                if file_shared {
                    s.push((b'1' + a.get_rank().to_index() as u8) as char);
                }
            }
        } else if capture {
            s.push((b'a' + a.get_file().to_index() as u8) as char);
        }
        if capture {
            s.push('x');
        }
        s.push_str(&b.to_string());
        if let Some(p) = mv.get_promotion() {
            s.push('=');
            s.push(letter(p));
        }
    }
    if after.status() == BoardStatus::Checkmate {
        s.push('#');
    } else if *after.checkers() != EMPTY {
        s.push('+');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn play(sequence: &str) -> Game {
        let mut g = Game::default();
        for m in sequence.split_whitespace() {
            assert!(g.play(m.parse().unwrap()));
        }
        g
    }
    #[test]
    fn engine_answers_and_undo() {
        let mut g = play("e2e4");
        assert!(g.play(search("3 e2e4").unwrap().parse().unwrap()));
        g.undo(Color::White);
        assert_eq!(g.board, Board::default());
        assert!(g.history.is_empty());
        assert!(search("3 e2e5").is_none());
    }
    #[test]
    fn special_moves() {
        let g = play("e2e4 a7a6 e4e5 d7d5 e5d6");
        assert_eq!(g.history.last().unwrap().notation, "exd6");
        let g = play("e2e4 e7e5 g1f3 b8c6 f1e2 d7d6 e1g1");
        assert_eq!(g.history.last().unwrap().notation, "O-O");
        let mut g = Game {
            board: "7k/P7/8/8/8/8/8/K7 w - - 0 1".parse().unwrap(),
            ..Game::default()
        };
        assert!(g.play("a7a8n".parse().unwrap()));
        assert_eq!(g.history[0].notation, "a8=N");
        assert!(g.result.is_some());
    }
    #[test]
    fn resignation_preserves_the_position_and_ends_play() {
        let mut g = play("e2e4");
        let board = g.board;
        g.resign();
        assert!(!g.play("e7e5".parse().unwrap()));
        assert!(!g.can_undo(Color::White));
        g.undo(Color::White);
        assert_eq!(g.board, board);
        assert_eq!(g.history.len(), 1);
        assert_eq!(g.result, Some("Schess wins by resignation"));
    }

    #[test]
    fn endings() {
        let mut g = play("f2f3 e7e5 g2g4 d8h4");
        assert_eq!(g.history[3].notation, "Qh4#");
        g.resign();
        assert_eq!(g.result, Some("Black wins by checkmate"));
        g.undo(Color::Black);
        assert_eq!(g.history.len(), 3);
        assert!(g.result.is_none());
        assert!(
            play("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8")
                .result
                .is_some()
        );
    }
}
