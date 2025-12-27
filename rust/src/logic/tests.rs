#![cfg(test)]

use crate::logic::{
	ActionResponse, GameState, PlayerColor,
	board::{Board, Pieces},
	mov::Move,
	piece::{Piece, PieceKind},
	pos::Pos,
};
use rand::SeedableRng as _;
use rand_chacha::ChaCha12Rng;
use std::str::FromStr as _;

macro_rules! action_sequence {
	[$gamestate:expr; $($player_color:tt [$($action:tt)*] $expected_response:tt;)*] => {{
		let mut gamestate = $gamestate;
		$(
			assert_eq!(gamestate.current_player_color(), player_color!($player_color));
			let response = action!(gamestate, $($action)*);
			assert!(matches!(response, response!($expected_response)));
		)*
		gamestate
	}};
}

macro_rules! action {
	($gamestate:expr, move $mov:literal) => {{
		let mov = Move::from_str($mov).expect(concat!($mov, " should be a move"));
		match $gamestate.try_move(mov) {
			Some(x) => x,
			None => panic!(
				"the move {mov} was illegal on the board {}",
				$gamestate.board.pieces.to_fen()
			),
		}
	}};
	($gamestate:expr, promote $kind:ident) => {
		$gamestate.promote(PieceKind::$kind)
	};
	($gamestate:expr, reroll $index:literal) => {
		$gamestate.reroll_rule($index)
	};
}

#[rustfmt::skip]
macro_rules! response {
	(same) => { ActionResponse::SameTurn };
	(new) => { ActionResponse::NewTurn };
	(end) => { ActionResponse::GameEnd { .. } };
}

#[rustfmt::skip]
macro_rules! player_color {
	(w) => { PlayerColor::White };
	(b) => { PlayerColor::Black };
}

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

#[test]
fn standard_to_en_passant_and_castle() {
	let gamestate = action_sequence![
		GameState::new_standard(0, ChaCha12Rng::from_rng(&mut rand::rng()));
		w [move "c2c4"] new; // start pawns advanture
		b [move "g7g6"] new; // move pawn out of way of bishop
		w [move "c4c5"] new; // continue pawns adventure
		b [move "f8g7"] new; // move bishop out of the way of castle
		w [move "h2h3"] new; // waiting...
		b [move "d7d5"] new; // black pawn in position
		w [move "c5d6"] new; // ### en passant move ###
		b [move "g8f6"] new; // move knight out of the way of castle
		w [move "b1a3"] new; // waiting...
		b [move "e8g8"] new; // ### castle move ###
	];
	assert_eq!(
		gamestate.board.pieces.to_fen(),
		"rnbq1rk1/ppp1ppbp/3P1np1/8/8/N6P/PP1PPPP1/R1BQKBNR"
	);
}
