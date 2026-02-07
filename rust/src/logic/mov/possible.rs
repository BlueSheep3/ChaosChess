use super::forward;
use crate::logic::{
	Rule,
	mov::Move,
	piece::{Piece, PieceKind},
	rule::RuleSet,
};
use godot::prelude::Vector2i;
use std::{cmp::Ordering, mem};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveProp {
	Castle,
	Regular {
		taking_type: TakingType,
		is_jumping: bool,
	},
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
		// 2. taking_type is more important than is_jumping
		// 3. is_jumping is inverted from it's regular Ord impl

		match (self, other) {
			(Self::Castle, Self::Castle) => Ordering::Equal,
			(Self::Castle, _) => Ordering::Less,
			(_, Self::Castle) => Ordering::Greater,
			(
				Self::Regular {
					taking_type: ttl,
					is_jumping: ijl,
				},
				Self::Regular {
					taking_type: ttr,
					is_jumping: ijr,
				},
			) => match ttl.cmp(ttr) {
				Ordering::Equal => ijr.cmp(ijl), // reversed comparison
				o => o,
			},
		}
	}
}
impl PartialOrd for MoveProp {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

impl Ord for TakingType {
	// 1. Take has higher priority than Walk
	// 2. can_en_passant is inverted from it's regular Ord impl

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
	fn walk(is_jumping: bool) -> Self {
		Self::Regular {
			taking_type: TakingType::Walk,
			is_jumping,
		}
	}

	fn take(is_jumping: bool) -> Self {
		Self::Regular {
			taking_type: TakingType::Take {
				can_en_passant: false,
			},
			is_jumping,
		}
	}

	fn en_passant(is_jumping: bool) -> Self {
		Self::Regular {
			taking_type: TakingType::Take {
				can_en_passant: true,
			},
			is_jumping,
		}
	}

	fn take_and_walk(is_jumping: bool) -> Vec<Self> {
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
/// - `piece` is at `mov.from`
/// - `mov.from != mov.to`
///
/// # Invariants
///
/// - the returned [`Vec`] is sorted by the priority of the [`MoveProp`]s.
pub fn get_move_properties(piece: Piece, mov: Move, rules: &RuleSet) -> Vec<MoveProp> {
	let mut vec = get_move_properties_unordered(piece, mov, rules);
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
			} else if delta.x == 0 {
				if delta.y.abs() == 1 || (!piece.has_moved && delta.y.abs() == 2) {
					return vec![MoveProp::walk(false)];
				}
			} else if delta.x.abs() == 1 && delta.y.abs() == 1 {
				return vec![MoveProp::en_passant(false)];
			}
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

/// # Invariants
///
/// All pawn double moves are straight.
pub fn is_pawn_double_move(piece: Piece, delta: Vector2i, rules: &RuleSet) -> bool {
	piece.kind == PieceKind::Pawn
		&& (rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward(piece.color))
		&& delta.x == 0
		&& delta.y.abs() == 2
}
