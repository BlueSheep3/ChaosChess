use super::forward;
use crate::logic::{
	Rule,
	mov::Move,
	piece::{Piece, PieceKind},
	rule::RuleSet,
};
use godot::prelude::Vector2i;

// TODO these is_possible_* functions are very messy, clean them up
// and make them propely organized.

// assumes that `piece` is at `mov.from`
pub fn is_move(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return false;
	}

	match piece.kind {
		PieceKind::Pawn => {
			(rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward)
				&& (
					// regular move
					(delta.y.abs() == 1 && (-1..=1).contains(&delta.x))
					// double move
					|| (!piece.has_moved && delta.y.abs() == 2 && delta.x == 0)
				)
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return true;
			}
			(delta.x.abs() == 2 && delta.y.abs() == 1) || (delta.x.abs() == 1 && delta.y.abs() == 2)
		}
		PieceKind::Bishop => {
			if rules.has(Rule::SwapRBMoves) {
				(delta.x == 0) ^ (delta.y == 0)
			} else {
				(delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO)
					|| (rules.has(Rule::BishopOneCardinal) && (delta.x.abs() == 1 && delta.y == 0)
						|| (delta.x == 0 && delta.y.abs() == 1))
			}
		}
		PieceKind::Rook => {
			if rules.has(Rule::SwapRBMoves) {
				(delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO)
					|| (rules.has(Rule::BishopOneCardinal) && (delta.x.abs() == 1 && delta.y == 0)
						|| (delta.x == 0 && delta.y.abs() == 1))
			} else {
				(delta.x == 0) ^ (delta.y == 0)
			}
		}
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
			|| ((!piece.has_moved || rules.has(Rule::KingCastleWithAnything))
				&& delta.y == 0 && delta.x.abs() == 2)
		}
	}
}

pub fn is_take(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return false;
	}

	match piece.kind {
		PieceKind::Pawn => {
			(rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward)
				&& (delta.y.abs() == 1 && delta.x.abs() == 1)
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return false;
			}
			is_move(piece, mov, rules)
		}
		PieceKind::King => {
			if rules.has(Rule::KingCantTake) {
				return false;
			}
			// regular move
			(-1..=1).contains(&delta.x) && (-1..=1).contains(&delta.y) && delta != Vector2i::ZERO
			// cannot take with castle
		}
		_ => is_move(piece, mov, rules),
	}
}

pub fn is_walk(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return false;
	}

	match piece.kind {
		PieceKind::Pawn => {
			(rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward)
				&& delta.x == 0
				&& (delta.y.abs() == 1 || (!piece.has_moved && delta.y.abs() == 2))
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return true;
			}
			is_move(piece, mov, rules)
		}
		_ => is_move(piece, mov, rules),
	}
}

pub fn is_pawn_double_move(piece: Piece, delta: Vector2i, rules: &RuleSet) -> bool {
	piece.kind == PieceKind::Pawn
		&& (rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward(piece.color))
		&& delta.x == 0
		&& delta.y.abs() == 2
}

pub fn is_castle_move(piece: Piece, delta: Vector2i, _rules: &RuleSet) -> bool {
	piece.kind == PieceKind::King && delta.x.abs() == 2 && delta.y == 0
}
