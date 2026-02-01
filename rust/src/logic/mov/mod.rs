mod legal;
mod possible;
mod types;
mod valid;

pub use legal::{MateState, calculate_mate_state, is_in_check, was_illegal};
pub use types::Move;
pub use valid::try_valid_move;

use super::{GameState, Pos};
use crate::logic::{
	BOARD_LEN, PlayerColor, Rule,
	board::{Board, PieceInst},
	piece::{PieceColor, PieceKind},
	rule::RuleSet,
};
use godot::prelude::Vector2i;
use std::borrow::Cow::{self, Borrowed};

pub fn get_all_moves_from(
	gamestate: Cow<GameState>,
	from: Pos,
	check_legality: bool,
) -> Vec<(Pos, bool)> {
	let mut to_positions = Vec::new();

	let this_player = gamestate.get_actionable_player();

	// PERF this is a very lazy approach of just iterating over all positions
	// you should replace this with something that actually understands how pieces move
	for to in Pos::all_unordered() {
		let mov = Move::new(from, to);
		let result = super::try_move(Borrowed(&gamestate), mov, check_legality);

		let Some((_, _, win)) = result else { continue };

		// this system is sticking around a bit for debugging purposes
		// this should never return true
		// in the future, this will return true when a move is valid but illegal
		let would_lose = match this_player {
			PlayerColor::White if win.white_loses => true,
			PlayerColor::Black if win.black_loses => true,
			_ => false,
		};

		to_positions.push((to, would_lose));
	}

	to_positions
}

pub fn find_all_promotable_pieces<'a>(board: &'a Board, rules: &RuleSet) -> Vec<PieceInst<'a>> {
	let mut insts = board
		.pieces
		.unordered_inst_iter()
		.filter(|p| {
			let piece = p.piece();
			if piece.kind != PieceKind::Pawn {
				return false;
			}
			let min_black_rank = if rules.has(Rule::EarlyPromote) { 2 } else { 0 };
			match piece.color {
				PieceColor::White => p.pos().y() >= (BOARD_LEN - 1) as u8 - min_black_rank,
				PieceColor::Black => p.pos().y() <= min_black_rank,
			}
		})
		.collect::<Vec<_>>();

	// Ensure that the instances are in a deterministic order.
	// Which order specifically is used here doesn't really matter,
	// but i feel like this order should typically be predictable by a human.
	// I don't think the id is ever relevant here, but this is just to be
	// sure that this is deterministic.
	insts.sort_by_key(|p| (p.pos().y(), p.pos().x(), p.id()));

	insts
}

fn forward(color: PieceColor) -> i32 {
	match color {
		PieceColor::White => 1,
		PieceColor::Black => -1,
	}
}

fn get_straight_dir(delta: Vector2i) -> Option<Vector2i> {
	(delta.x.abs() == delta.y.abs() || ((delta.x == 0) ^ (delta.y == 0))).then(|| delta.sign())
}
