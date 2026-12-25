use crate::bitboard::BitBoard;
use crate::chess_move::ChessMove;
use crate::file::File;
use crate::magic::between;
use crate::square::Square;

/// A castle: where the king and the rook stand, and where they land.
///
/// Both land on the same squares in standard chess and in Chess960: the king on the G file and the
/// rook on the F file (king side), or the king on the C file and the rook on the D file (queen
/// side).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Castle {
    pub king_from: Square,
    pub king_to: Square,
    pub rook_from: Square,
    pub rook_to: Square,
}

impl Castle {
    /// The castle of a king on `king` with a rook on `rook`, both on the same back rank.
    #[inline]
    pub(crate) fn new(king: Square, rook: Square) -> Castle {
        let (king_file, rook_file) = if rook.get_file() > king.get_file() {
            (File::G, File::F)
        } else {
            (File::C, File::D)
        };
        Castle {
            king_from: king,
            king_to: Square::make_square(king.get_rank(), king_file),
            rook_from: rook,
            rook_to: Square::make_square(king.get_rank(), rook_file),
        }
    }

    /// The squares the king crosses, and the one it lands on.  None of them may be attacked.
    #[inline]
    pub fn king_path(&self) -> BitBoard {
        between(self.king_from, self.king_to) | BitBoard::from_square(self.king_to)
    }

    /// The squares that must be empty: those that the king and the rook cross or land on, except
    /// for the two they start from.
    #[inline]
    pub fn path(&self) -> BitBoard {
        let rook_path = between(self.rook_from, self.rook_to) | BitBoard::from_square(self.rook_to);
        (self.king_path() | rook_path)
            & !(BitBoard::from_square(self.king_from) | BitBoard::from_square(self.rook_from))
    }

    /// Is this a castle of standard chess, with the king on the E file and the rook in the corner?
    #[inline]
    pub fn is_standard(&self) -> bool {
        self.king_from.get_file() == File::E
            && (self.rook_from.get_file() == File::H || self.rook_from.get_file() == File::A)
    }

    /// The `ChessMove` that plays this castle.
    ///
    /// A standard castle is written as usual, with the king moving two squares ("e1g1").  Any
    /// other castle is written as the king taking its own rook ("g1h1"), as in the UCI protocol
    /// for Chess960.  Writing where the king lands would not do: it may be a square next to it,
    /// as in a normal king move, or the one it is already on.
    #[inline]
    pub fn chess_move(&self) -> ChessMove {
        let dest = if self.is_standard() {
            self.king_to
        } else {
            self.rook_from
        };
        ChessMove::new(self.king_from, dest, None)
    }
}

#[cfg(test)]
use crate::board::Board;
#[cfg(test)]
use crate::movegen::MoveGen;
#[cfg(test)]
use std::str::FromStr;

/// The castles that are legal in a position, as moves.
#[cfg(test)]
fn legal_castles(fen: &str) -> Vec<String> {
    let board = Board::from_str(fen).unwrap();
    MoveGen::new_legal(&board)
        .filter(|m| board.castle_of(*m).is_some())
        .map(|m| m.to_string())
        .collect()
}

#[test]
fn test_castle_notation() {
    // two squares in standard chess, onto the rook otherwise
    assert_eq!(
        legal_castles("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1"),
        ["e1c1", "e1g1"]
    );
    assert_eq!(
        legal_castles("4k3/8/8/8/8/8/8/R4K1R w KQ - 0 1"),
        ["f1a1", "f1h1"]
    );
}

#[test]
fn test_castle_past_a_king_that_stays() {
    let board = Board::from_str("4k3/8/8/8/8/8/8/6KR w K - 0 1").unwrap();
    let after = board.make_move_new(ChessMove::new(Square::G1, Square::H1, None));
    assert_eq!(after.to_string(), "4k3/8/8/8/8/8/8/5RK1 b - - 0 1");
}

#[test]
fn test_castle_swaps_king_and_rook() {
    let board = Board::from_str("4k3/8/8/8/8/8/8/5KR1 w K - 0 1").unwrap();
    let after = board.make_move_new(ChessMove::new(Square::F1, Square::G1, None));
    assert_eq!(after.to_string(), "4k3/8/8/8/8/8/8/5RK1 b - - 0 1");
}

#[test]
fn test_castling_rook_was_the_shield() {
    // the rook on b1 shields c1 from the rook on a1, but not once it has moved to d1
    assert!(legal_castles("4k3/8/8/8/8/8/8/rR2K3 w Q - 0 1").is_empty());
    assert_eq!(legal_castles("4k3/8/8/8/8/8/8/nR2K3 w Q - 0 1"), ["e1b1"]);
}

#[test]
fn test_castling_field() {
    let read = |fen: &str| Board::from_str(fen).map(|board| board.to_string());

    // Shredder-FEN and X-FEN name the same rooks
    let start = "bbqnnrkr/pppppppp/8/8/8/8/PPPPPPPP/BBQNNRKR w";
    let xfen = format!("{} KQkq - 0 1", start);
    assert_eq!(read(&xfen).unwrap(), xfen);
    assert_eq!(read(&format!("{} HFhf - 0 1", start)).unwrap(), xfen);

    // "K" is the outermost rook; an inner one is named by its file, and is another position
    let inner = "4k3/8/8/8/8/8/8/4K1RR w G - 0 1";
    let outer = "4k3/8/8/8/8/8/8/4K1RR w K - 0 1";
    assert_eq!(read(inner).unwrap(), inner);
    assert_eq!(read(outer).unwrap(), outer);
    let (inner, outer) = (
        Board::from_str(inner).unwrap(),
        Board::from_str(outer).unwrap(),
    );
    assert_ne!(inner, outer);
    assert_ne!(inner.get_hash(), outer.get_hash());

    // no such rook, no king on the back rank, two rooks on the same side, not a castling letter
    for fen in &[
        "4k3/8/8/8/8/8/8/R3K3 w K - 0 1",
        "4k3/8/8/8/8/8/8/R3K3 w H - 0 1",
        "4k3/8/8/8/8/4K3/8/R7 w Q - 0 1",
        "4k3/8/8/8/8/4K3/8/R7 w A - 0 1",
        "4k3/8/8/8/8/8/8/4K1RR w GH - 0 1",
        "4k3/8/8/8/8/8/8/R3K2R w KQx - 0 1",
    ] {
        assert!(read(fen).is_err(), "{}", fen);
    }
}

#[test]
fn test_lost_rights_leave_no_trace() {
    // once the right is gone, so is the memory of which rook had it
    let board = Board::from_str("4k3/8/8/8/8/8/8/1K3R2 w F - 0 1").unwrap();
    let after = board.make_move_new(ChessMove::new(Square::F1, Square::F2, None));
    let same = Board::from_str("4k3/8/8/8/8/8/5R2/1K6 b - - 0 1").unwrap();
    assert_eq!(after, same);
    assert_eq!(after.get_hash(), same.get_hash());
}
