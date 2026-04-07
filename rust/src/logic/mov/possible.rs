// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use super::forward;
use crate::logic::{
	Board, PlayerColor, Rule,
	mov::Move,
	piece::{Piece, PieceKind},
	rule::RuleSet,
};
use godot::prelude::Vector2i;
use std::{cmp::Ordering, mem};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveProp {
	// Invariant: must be straight
	Castle,
	Regular(RegularMoveProp),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegularMoveProp {
	pub taking_type: TakingType,
	pub is_jumping: bool,
	// Invariant: if this is true, the move must be straight
	pub en_passant_trail: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakingType {
	Take { can_en_passant: bool },
	Walk,
}

// this expresses the priority of each MoveProp.
// if X < Y, then X has a higher priority than Y.
// this is so that [T]::sort will put them in the correct order.
impl Ord for MoveProp {
	fn cmp(&self, other: &Self) -> Ordering {
		// 1. Castle has higher priority than Regular

		match (self, other) {
			(Self::Castle, Self::Castle) => Ordering::Equal,
			(Self::Castle, _) => Ordering::Less,
			(_, Self::Castle) => Ordering::Greater,
			(Self::Regular(reg_left), Self::Regular(reg_right)) => reg_left.cmp(reg_right),
		}
	}
}
impl PartialOrd for MoveProp {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

// this expresses the priority of each MoveProp.
// if X < Y, then X has a higher priority than Y.
// this is so that [T]::sort will put them in the correct order.
impl Ord for RegularMoveProp {
	fn cmp(&self, other: &Self) -> Ordering {
		// 1. taking_type is more important than is_jumping
		// 2. is_jumping is more important than en_passant_trail
		// 3. jumping moves have priority over grounded moves
		// 4. moves that don't leave en passant trails have priority over ones that do

		let Self {
			taking_type: ttl,
			is_jumping: ijl,
			en_passant_trail: eptl,
		} = self;
		let Self {
			taking_type: ttr,
			is_jumping: ijr,
			en_passant_trail: eptr,
		} = other;
		match ttl.cmp(ttr) {
			// note the reversed comparison
			Ordering::Equal => match ijr.cmp(ijl) {
				Ordering::Equal => eptl.cmp(eptr),
				o => o,
			},
			o => o,
		}
	}
}
impl PartialOrd for RegularMoveProp {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for TakingType {
	// 1. Take has higher priority than Walk
	// 2. moves that can en passant have priority over ones that can't

	fn cmp(&self, other: &Self) -> Ordering {
		match (self, other) {
			(
				Self::Take {
					can_en_passant: cepl,
				},
				Self::Take {
					can_en_passant: cepr,
				},
			) => cepr.cmp(cepl), // reversed comparison
			(Self::Take { .. }, _) => Ordering::Less,
			(_, Self::Take { .. }) => Ordering::Greater,
			(Self::Walk, Self::Walk) => Ordering::Equal,
		}
	}
}
impl PartialOrd for TakingType {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl MoveProp {
	pub fn walk(is_jumping: bool) -> Self {
		Self::Regular(RegularMoveProp {
			taking_type: TakingType::Walk,
			is_jumping,
			en_passant_trail: false,
		})
	}

	pub fn take(is_jumping: bool) -> Self {
		Self::Regular(RegularMoveProp {
			taking_type: TakingType::Take {
				can_en_passant: false,
			},
			is_jumping,
			en_passant_trail: false,
		})
	}

	pub fn en_passant(is_jumping: bool) -> Self {
		Self::Regular(RegularMoveProp {
			taking_type: TakingType::Take {
				can_en_passant: true,
			},
			is_jumping,
			en_passant_trail: false,
		})
	}

	pub fn walk_en_passant_trail(is_jumping: bool) -> Self {
		Self::Regular(RegularMoveProp {
			taking_type: TakingType::Walk,
			is_jumping,
			en_passant_trail: true,
		})
	}

	pub fn take_and_walk(is_jumping: bool) -> Vec<Self> {
		vec![Self::take(is_jumping), Self::walk(is_jumping)]
	}
}

/// Gets the properties that the move `mov` has,
/// or returns an empty [`Vec`] if the move is not possible.
///
/// Note that there may be multiple moves with different properties that all
/// start at the same pos and end at the same pos. Because of this, this function
/// may return multiple [`MoveProp`]s.
/// These are ordered in the correct priority, with the highest priority being first,
/// so you should always try out the moves in this order.
///
/// # Assumptions
///
/// - the space at `mov.from` is not empty.
///
/// # Invariants
///
/// - the returned [`Vec`] is sorted by the priority of the [`MoveProp`]s.
pub fn get_move_properties_with_exceptions(
	board: &Board,
	mov: Move,
	this_player: PlayerColor,
	rules: &RuleSet,
) -> Vec<MoveProp> {
	let mut inst = board.pieces.get(mov.from).unwrap();

	if rules.has(Rule::CopyMovesFromBehind)
		&& let Some(behind_pos) = mov.from.add([0, -forward(this_player.into_piece_color())])
		&& let Some(behind_inst) = board.pieces.get(behind_pos)
	{
		inst = behind_inst;
	}

	if rules.has(Rule::PawnRankValueMoves) && inst.piece.kind == PieceKind::Pawn {
		let value = inst.get_value(rules);
		let mut vec = Vec::new();
		for kind in PieceKind::all() {
			// pretend that this pawn promotes to `kind` and see what value and moves it has.
			// this also gives the pawn its standard pawn moves, since its value is equal to itself.
			let mut sim_inst = *inst;
			sim_inst.piece.kind = kind;
			if value == sim_inst.get_value(rules) {
				vec.extend(get_move_properties_unordered(sim_inst.piece, mov, rules));
			}
		}
		vec.sort();
		return vec;
	}

	let mut vec = get_move_properties_unordered(inst.piece, mov, rules);
	vec.sort();
	vec
}

fn get_move_properties_unordered(piece: Piece, mov: Move, rules: &RuleSet) -> Vec<MoveProp> {
	debug_assert!(mov.from != mov.to);

	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return Vec::new();
	}

	let mut bishop_check = is_usual_bishop_move(delta)
		|| (rules.has(Rule::BishopOneCardinal)
			&& ((delta.x.abs() == 1 && delta.y == 0) || (delta.x == 0 && delta.y.abs() == 1)));
	let mut rook_check = is_usual_rook_move(delta);
	if rules.has(Rule::SwapRBMoves) {
		mem::swap(&mut bishop_check, &mut rook_check);
	}

	match piece.kind {
		PieceKind::Pawn => {
			if delta.y.signum() != forward && !rules.has(Rule::BackwardsPawns) {
				return Vec::new();
			}
			let mut vec = Vec::new();
			if rules.has(Rule::PawnForwardRookTake) && rook_check && delta.y != 0 {
				vec.push(MoveProp::take(false));
			}
			if delta.x == 0 {
				if delta.y.abs() == 1 {
					vec.push(MoveProp::walk(false));
				} else if !piece.has_moved && delta.y.abs() == 2 {
					vec.push(MoveProp::walk_en_passant_trail(false));
				}
			} else if delta.x.abs() == 1 && delta.y.abs() == 1 {
				vec.push(MoveProp::en_passant(false));
			}
			return vec;
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return vec![MoveProp::walk(true)];
			}
			if is_usual_knight_move(delta) {
				return MoveProp::take_and_walk(true);
			}
		}
		PieceKind::Bishop => {
			if bishop_check {
				return MoveProp::take_and_walk(rules.has(Rule::JumpingBishops));
			}
		}
		PieceKind::Rook => {
			if rook_check {
				return MoveProp::take_and_walk(rules.has(Rule::JumpingRooks));
			}
		}
		PieceKind::Queen => {
			if is_usual_rook_move(delta) || is_usual_bishop_move(delta) {
				return MoveProp::take_and_walk(false);
			}
		}
		PieceKind::King => {
			if (-1..=1).contains(&delta.x) && (-1..=1).contains(&delta.y) {
				let mut vec = vec![MoveProp::walk(false)];
				if !rules.has(Rule::KingCantTake) {
					vec.push(MoveProp::take(false));
				}
				return vec;
			} else if (!piece.has_moved || rules.has(Rule::KingCastleWithAnything))
				&& delta.x.abs() == 2
				&& delta.y == 0
			{
				return vec![MoveProp::Castle];
			}
		}
	}

	Vec::new()
}

fn is_usual_knight_move(delta: Vector2i) -> bool {
	(delta.x.abs() == 2 && delta.y.abs() == 1) || (delta.x.abs() == 1 && delta.y.abs() == 2)
}

fn is_usual_rook_move(delta: Vector2i) -> bool {
	delta.x == 0 || delta.y == 0
}

fn is_usual_bishop_move(delta: Vector2i) -> bool {
	delta.x.abs() == delta.y.abs()
}
