#![cfg(test)]

use crate::logic::{
	Pos,
	board::{Board, Pieces},
	piece::{Piece, PieceKind},
};

#[test]
fn standard_pieces_fen() {
	let board = Board::new_standard();
	let fen = board.pieces.to_fen();
	let expected = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
	assert_eq!(fen, expected);
}

#[test]
fn pieces_parse_fen() {
	let fen = "rnbqkbnr/pppppppp/8/8/4!P3/8/PPPP1PPP/RNBQKBNR";
	let pieces = Pieces::from_fen(fen).unwrap();

	let mut expected = Piece::white(PieceKind::Pawn);
	expected.has_moved = true;
	assert_eq!(
		pieces.get(Pos::new_const::<4, 3>()).map(|p| p.piece()),
		Some(expected)
	);

	let expected = Piece::black(PieceKind::King);
	assert_eq!(
		pieces.get(Pos::new_const::<4, 7>()).map(|p| p.piece()),
		Some(expected)
	);
}
