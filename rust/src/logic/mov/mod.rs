use super::{
	PlayerColor, WinState,
	board::Board,
	piece::{Piece, PieceColor, PieceKind, PieceValue},
	pos::Pos,
	rule::RuleSet,
};
use godot::prelude::Vector2i;
use std::fmt::{self, Debug, Display};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move {
	pub from: Pos,
	pub to: Pos,
}

impl Move {
	pub fn new(from: Pos, to: Pos) -> Self {
		Self { from, to }
	}

	pub fn delta(self) -> Vector2i {
		Vector2i::new(
			self.to.x() as i32 - self.from.x() as i32,
			self.to.y() as i32 - self.from.y() as i32,
		)
	}
}

impl Display for Move {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}{}", self.from, self.to)
	}
}

impl Debug for Move {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		<Self as Display>::fmt(self, f)
	}
}

pub fn try_move(mut board: Board, mov: Move, rules: &RuleSet) -> Option<(WinState, Board)> {
	if !is_valid_move(&board, mov, rules) {
		return None;
	}

	// TODO check legality of move

	// TODO danger pos

	if let Some(move_response) = try_move_en_passant(board.clone(), mov, rules) {
		return Some(move_response);
	}

	let mut win = None;
	if let Some(to_piece) = board.pieces.get(mov.to) {
		let id = to_piece.id();
		win = kill_piece(&mut board, id, rules);
	}
	if let Some(mut from_piece) = board.pieces.get_mut(mov.from) {
		assert!(
			from_piece.relocate(mov.to),
			"kill should guarantee that mov.to is empty"
		);

		let piece = *from_piece.piece();
		if is_pawn_double_move(piece, mov.delta()) {
			let en_passant_pos = mov.to.add([0, -pawn_forward(piece)]).unwrap();
			let id = from_piece.id();
			board.push_future_en_passant(id, en_passant_pos);
		}
	}

	Some((win, board))
}

// invariant: killing a piece at a pos X will guarantee that the space at X will be empty.
// assumes that piece_id is an id of a piece that exists on this board.
// returns true if this wins the game
fn kill_piece(board: &mut Board, piece_id: usize, rules: &RuleSet) -> WinState {
	let piece = board
		.pieces
		.by_id_mut(piece_id)
		.expect("piece_id should be the id of a piece on this board");

	let win = piece.piece().get_value(rules) == PieceValue::Infinity;
	let win = win.then(|| match piece.piece().color {
		PieceColor::White => PlayerColor::White,
		PieceColor::Black => PlayerColor::Black,
	});

	piece.remove();

	win
}

fn try_move_en_passant(mut board: Board, mov: Move, rules: &RuleSet) -> Option<(WinState, Board)> {
	// this function must check the following things:
	// 1. the piece being moved is a pawn
	// 2. its moving to an en passant pos
	// 3. that en passant pos is empty
	// 4. if the en passant pawn was copied to the en passant pos, this piece could take it
	// it will then perform the en passant

	let piece = board.pieces.get(mov.from)?.piece();

	if piece.kind != PieceKind::Pawn {
		return None;
	}
	let ep_id = board.remove_active_en_passant_at(mov.to)?;

	let mut board_clone = board.clone();
	// this checks that piece ep_id exists and that mov.to is empty
	board_clone.pieces.clone_id_to(ep_id, mov.to)?;

	if !is_valid_move(&board_clone, mov, rules) {
		return None;
	}

	// we already know that piece with id ep_id exists
	let win = kill_piece(&mut board, ep_id, rules);

	assert!(board.pieces.get_mut(mov.from).unwrap().relocate(mov.to));
	Some((win, board))
}

fn is_valid_move(board: &Board, mov: Move, rules: &RuleSet) -> bool {
	let Some(piece) = board.pieces.get(mov.from) else {
		return false;
	};
	let piece = piece.piece();
	if !is_possible_move(piece, mov, rules) {
		return false;
	}

	todo!()
}

// assumes that `piece` is at `mov.from`
fn is_possible_move(piece: Piece, mov: Move, _rules: &RuleSet) -> bool {
	let delta = mov.delta();
	match piece.kind {
		PieceKind::Pawn => {
			let forward = pawn_forward(piece);
			(delta.y == forward && (-1..=1).contains(&delta.x))
				|| (delta.y == 2 * forward && delta.x == 0)
		}
		PieceKind::Knight => {
			(delta.x.abs() == 2 && delta.y.abs() == 1) || (delta.x.abs() == 1 && delta.y.abs() == 2)
		}
		PieceKind::Bishop => delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO,
		PieceKind::Rook => (delta.x == 0) ^ (delta.y == 0),
		PieceKind::Queen => {
			// rook
			((delta.x == 0) ^ (delta.y == 0))
			// bishop
			|| (delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO)
		}
		PieceKind::King => {
			// regular move
			((-1..=1).contains(&delta.x) && (-1..=1).contains(&delta.y) && delta != Vector2i::ZERO)
			// castle
			|| (!piece.has_moved && delta.y == 0 && delta.x.abs() == 2)
		}
	}
}

fn is_possible_take(piece: Piece, mov: Move, _rules: &RuleSet) -> bool {
	match piece.kind {
		PieceKind::Pawn => {
			let forward = pawn_forward(piece);
			let delta = mov.delta();
			delta.y == forward && delta.x.abs() == 1
		}
		_ => is_possible_move(piece, mov, _rules),
	}
}

fn pawn_forward(pawn: Piece) -> i32 {
	match pawn.color {
		PieceColor::White => 1,
		PieceColor::Black => -1,
	}
}

fn is_pawn_double_move(piece: Piece, delta: Vector2i) -> bool {
	piece.kind == PieceKind::Pawn && delta.x == 0 && delta.y == 2 * pawn_forward(piece)
}
