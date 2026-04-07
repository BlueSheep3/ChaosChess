// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

mod legal;
mod possible;
mod types;
mod valid;

pub use legal::{MateState, calculate_mate_state, is_in_check, was_illegal};
#[allow(unused)] // used in tests
pub use possible::{MoveProp, RegularMoveProp, TakingType};
pub use types::Move;
pub use valid::try_valid_move;

use super::{GameState, Pos};
use crate::logic::{
	BOARD_LEN, Rule,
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

	let this_player = gamestate.actionable_player();

	// PERF this is a very lazy approach of just iterating over all positions
	// you should replace this with something that actually understands how pieces move
	for to in Pos::all_unordered() {
		let mov = Move::new(from, to);
		let result = super::try_move(Borrowed(&gamestate), mov, check_legality);

		let Some((_, _, win)) = result else { continue };

		// In the future, you should return moves which are valid but illegal
		// with the second part of the pair being true.
		// That way, those moves can be displayed red.

		to_positions.push((to, win.loses(this_player)));
	}

	to_positions
}

pub fn find_all_promotable_pieces<'a>(board: &'a Board, rules: &RuleSet) -> Vec<&'a PieceInst> {
	let mut insts = board
		.pieces
		.unordered_inst_iter()
		.filter(|p| {
			let piece = p.piece;
			if piece.kind != PieceKind::Pawn {
				return false;
			}
			let min_rank = if rules.has(Rule::EarlyPromote) { 5 } else { 7 };
			get_rank(p.pos.y(), piece.color) >= min_rank
		})
		.collect::<Vec<_>>();

	// Ensure that the instances are in a deterministic order.
	// Which order specifically is used here doesn't really matter,
	// but i feel like this order should typically be predictable by a human.
	// I don't think the id is ever relevant here, but this is just to be
	// sure that this is deterministic.
	insts.sort_by_key(|p| (p.pos.y(), p.pos.x(), p.id));

	insts
}

fn forward(color: PieceColor) -> i32 {
	match color {
		PieceColor::White => 1,
		PieceColor::Black => -1,
	}
}

pub fn get_rank(y: u8, color: PieceColor) -> u8 {
	match color {
		PieceColor::White => y,
		PieceColor::Black => (BOARD_LEN - 1) as u8 - y,
	}
}

fn get_straight_dir(delta: Vector2i) -> Option<Vector2i> {
	(delta.x.abs() == delta.y.abs() || ((delta.x == 0) ^ (delta.y == 0))).then(|| delta.sign())
}
