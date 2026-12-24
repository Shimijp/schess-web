use chess::{ALL_SQUARES, Board, Color};
use schess::{
    eval::{Score, get_piece_value},
    negamax::{Frame, negamax},
};
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
mod app;

const MAX_DEPTH: usize = 7;

// Called in the worker. Replaying UCI moves retains castling and en passant rights.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn search(request: &str) -> Option<String> {
    let mut words = request.split_whitespace();
    let depth = words.next()?.parse::<usize>().ok()?.clamp(1, MAX_DEPTH);
    let mut board = Board::default();
    for word in words {
        let mv = word.parse().ok()?;
        if !board.legal(mv) {
            return None;
        }
        board = board.make_move_new(mv);
    }
    // Use Schess's UCI root evaluation and search window.
    let mut score = Score::default();
    for sq in ALL_SQUARES {
        if let Some(piece) = board.piece_on(sq) {
            let color = board.color_on(sq)?;
            let value = get_piece_value(piece, sq, color);
            score = if color == Color::White {
                score + value
            } else {
                score - value
            };
        }
    }
    let mut frame = Frame::new(
        board, score, None, None, 0, -1_000_000, -1_000_000, 1_000_000,
    );
    negamax(&mut frame, depth, &mut HashMap::new()).map(|m| m.to_string())
}

#[cfg(any(test, target_arch = "wasm32"))]
mod game;

#[cfg(any(test, target_arch = "wasm32"))]
mod motion;
