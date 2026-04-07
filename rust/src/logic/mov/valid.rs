// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use super::{
	forward,
	possible::{self, MoveProp, RegularMoveProp, TakingType},
};
use crate::{
	all_pairs,
	logic::{
		Action, ActionKind, BOARD_LEN, GameState, Rule, WinState,
		board::{Board, PieceInst},
		mov::Move,
		piece::{Piece, PieceColor, PieceKind, PieceValue},
		pos::Pos,
		rule::RuleSet,
	},
};
use godot::prelude::Vector2i;
use std::borrow::Cow::{self, Borrowed, Owned};

pub fn try_valid_move(
	gamestate: Cow<GameState>,
	mov: Move,
	rules: &RuleSet,
) -> Option<(WinState, GameState)> {
	// ######################
	// # POSSIBILITY CHECKS #
	// ######################

	if mov.from == mov.to {
		return None;
	}

	let this_player = gamestate.actionable_player();
	let from_piece = gamestate.board.pieces.get(mov.from)?.piece;
	if this_player != from_piece.color.into_player_color() {
		return None;
	}

	let props =
		possible::get_move_properties_with_exceptions(&gamestate.board, mov, this_player, rules);
	// when props is empty, this move is not possible.
	// the code below must return None when props is empty.

	// #################
	// # PERFORM MOVES #
	// #################

	for prop in props {
		let x = match prop {
			MoveProp::Castle => try_valid_castle_move(Borrowed(&gamestate), mov, rules),
			MoveProp::Regular(reg) => try_valid_regular_move(Borrowed(&gamestate), mov, reg, rules),
		};
		// found a valid move -> use that one and finish this action
		if x.is_some() {
			return x;
		}
	}

	None
}

/// # Assumptions
///
/// - there is a piece at `mov.from`
pub fn try_valid_regular_move(
	gamestate: Cow<GameState>,
	mov: Move,
	reg: RegularMoveProp,
	rules: &RuleSet,
) -> Option<(WinState, GameState)> {
	let board = &gamestate.board;
	let from_inst = *board.pieces.get(mov.from).unwrap();
	let from_piece = from_inst.piece;
	let from_id = from_inst.id;

	// ###################
	// # VALIDITY CHECKS #
	// ###################

	if rules.has(Rule::MoveAtLeast3ManhattenDist) {
		let abs = mov.delta().abs();
		if abs.x + abs.y < 3 {
			return None;
		}
	}

	if rules.has(Rule::NoMoveWithPieceInFront)
		&& let Some(infront) = mov.from.add([0, forward(from_piece.color)])
		&& board.pieces.get(infront).is_some()
	{
		return None;
	}

	if !reg.is_jumping && is_move_between_blocked(board, mov, from_piece, rules) {
		return None;
	}

	if rules.has(Rule::LonelyCantMove)
		&& mov
			.from
			.adjacent8()
			.into_iter()
			.all(|pos| board.pieces.get(pos).is_none())
	{
		return None;
	}

	if rules.has(Rule::OnlyMoveFromKingRectangle) {
		let positions = board
			.pieces
			.unordered_inst_iter()
			.filter(|p| p.get_value(rules) == PieceValue::INFINITY)
			.map(|p| p.pos)
			.collect::<Vec<_>>();

		let mut pairs = all_pairs(&positions).peekable();
		let at_least_one_pair = pairs.peek().is_some();
		let in_rectangle = pairs.any(|[&a, &b]| mov.from.is_in_rectangle(a, b));

		if at_least_one_pair && !in_rectangle {
			return None;
		}
	}

	if rules.has(Rule::OnlyMoveToPieceRectangle) {
		let positions = board
			.pieces
			.unordered_inst_iter()
			.filter(|p| p.piece.kind == from_piece.kind)
			.map(|p| p.pos)
			.collect::<Vec<_>>();

		let mut pairs = all_pairs(&positions).peekable();
		let at_least_one_pair = pairs.peek().is_some();
		let in_rectangle = pairs.any(|[&a, &b]| mov.to.is_in_rectangle(a, b));

		if at_least_one_pair && !in_rectangle {
			return None;
		}
	}

	// #####################
	// # DO IMMEDIATE MOVE #
	// #####################

	let mut win_state = WinState::new(false, false);
	let mut is_valid_take = false;
	let mut mut_gamestate;

	match reg.taking_type {
		TakingType::Take { can_en_passant: _ } => {
			// you need to make sure that the immediate take works,
			// but linked takes will be checked inside the loop for those kills
			if let Some(p) = board.pieces.get(mov.to)
				&& !is_piece_takable(from_inst, *p, rules)
			{
				return None;
			}

			if rules.has(Rule::TakingSwaps) {
				// doing a swap via this rule still counts as a take,
				// even though you didnt actually kill any piece,
				// however, you still need to perform a swap for this to count towards validity
				// (think about what happens during a pawn take to an empty space)
				if board.pieces.get(mov.to).is_some() {
					is_valid_take = true;
				}

				mut_gamestate = gamestate.into_owned();
				do_swap_relocation(&mut mut_gamestate.board, mov, rules);
				if mut_gamestate.board.pieces.by_id(from_id).is_some() {
					link_regular_move(&mut mut_gamestate.board, mov, from_id, reg, rules);
				}
			} else {
				if let Some(to_piece) = board.pieces.get(mov.to) {
					// kill immediate piece
					let to_piece = *to_piece;
					let (new_gamestate, new_win_state) =
						kill_piece(gamestate, from_id, to_piece, rules)?;
					mut_gamestate = new_gamestate;
					win_state = win_state.or(new_win_state);
					is_valid_take = true;
				} else {
					// when taking links, mov.to may be empty, which will be valid,
					// if the move takes something when killing at linked positions
					mut_gamestate = gamestate.into_owned();
				}

				// FIXME the kill_piece function may have replaced this with a
				// different piece. in that case, this should do nothing.
				// it currently just does the same relocation.
				maybe_relocate_and_link_regular_move(&mut mut_gamestate.board, mov, reg, rules);
			}

			if rules.has(Rule::SelfExplodingTakes) {
				for pos in mov.to.adjacent8() {
					if let Some(inst) = mut_gamestate.board.pieces.get(pos) {
						if inst.piece.color != from_piece.color {
							continue;
						}
						// this intentionally does not check is_piece_takable
						if let Some((new_board, new_win_state)) =
							kill_piece(Borrowed(&mut_gamestate), from_id, *inst, rules)
						{
							mut_gamestate = new_board;
							win_state = win_state.or(new_win_state);
							// killing here does not set is_valid_take. Otherwise you could do a
							// pawn take to nothing, if you are next to one of your own pieces.
						}
					}
				}
			}
		}
		TakingType::Walk => {
			if board.pieces.get(mov.to).is_some() {
				return None;
			}
			mut_gamestate = gamestate.into_owned();
			maybe_relocate_and_link_regular_move(&mut mut_gamestate.board, mov, reg, rules);
		}
	}
	let mut gamestate = mut_gamestate;

	// ###############################
	// # MAYBE KILL LINKED POSITIONS #
	// ###############################

	// The piece that is currently moving might have already been killed,
	// or moved somewhere else, meaning it doesn't actually move to mov.to.
	// Still, these linked kills should happen, because you typically think
	// about a move as doing all of these things at the same time.

	if let TakingType::Take { can_en_passant } = reg.taking_type {
		for link in gamestate
			.board
			.get_active_links_at(mov.to)
			.collect::<Vec<_>>()
		{
			if link.is_en_passant && !can_en_passant {
				continue;
			}
			// This uses from_piece, which describes what the piece looked like at the
			// start of the move. However it might have changed during this process, due
			// to the kill_piece calls. The piece might have dissapeared during that time
			// as well though, which would stop all future en passant attempts, which i
			// think is a weirder and more common side effect, which this avoids.
			// Also note that mov.from is being used, despite the piece having already moved.
			if let Some((new_board, new_win_state)) =
				try_linked_kill(Borrowed(&gamestate), from_inst, link.id, rules)
			{
				gamestate = new_board;
				win_state = win_state.or(new_win_state);
				is_valid_take = true;
			}
		}

		// killing at mirrored positions behaves a lot like linked positions
		macro_rules! mirrored_takes {
			($rule:expr, $x:expr, $y:expr $(,)?) => {
				if rules.has($rule) {
					let mirrored = Pos::from_u8($x, $y).unwrap();
					if let Some(target) = gamestate.board.pieces.get(mirrored)
						&& let Some((new_gamestate, new_win_state)) =
							try_linked_kill(Borrowed(&gamestate), from_inst, target.id, rules)
					{
						gamestate = new_gamestate;
						win_state = win_state.or(new_win_state);
						is_valid_take = true;
					}
				}
			};
		}
		mirrored_takes!(
			Rule::RankMirroredTakes,
			mov.to.x(),
			BOARD_LEN as u8 - mov.to.y() - 1,
		);
		mirrored_takes!(
			Rule::FileMirroredTakes,
			BOARD_LEN as u8 - mov.to.x() - 1,
			mov.to.y(),
		);
	}

	if matches!(reg.taking_type, TakingType::Take { .. }) && !is_valid_take {
		// despite this being a take, no piece was killed, so the take is not valid
		// (with certain rules, you might not have to kill anything for is_valid_take to be set to true)
		return None;
	}

	if rules.has(Rule::PawnWalkExtraMove)
		&& from_piece.kind == PieceKind::Pawn
		&& matches!(reg.taking_type, TakingType::Walk)
		&& matches!(
			gamestate.current_action().kind,
			ActionKind::Move {
				added_on_turn_start: true,
			},
		) {
		let move_action = Action {
			player: gamestate.actionable_player(),
			kind: ActionKind::Move {
				added_on_turn_start: false,
			},
		};
		gamestate.actions.insert(1, move_action);
		gamestate.board.push_future_link(mov.to, from_id, true);
	}

	Some((win_state, gamestate))
}

pub fn try_valid_castle_move(
	mut gamestate: Cow<GameState>,
	mov: Move,
	rules: &RuleSet,
) -> Option<(WinState, GameState)> {
	debug_assert!(super::get_straight_dir(mov.delta()).is_some());

	let from_inst = gamestate.board.pieces.get(mov.from).unwrap();
	let from_piece = from_inst.piece;
	let from_id = from_inst.id;
	let dir = mov.delta().sign();

	let mut win_state = WinState::new(false, false);

	// #############
	// # ROOK MOVE #
	// #############

	let rook = get_castle_rook(&gamestate.board, mov, from_piece.color, rules)?;
	let rook_from_pos = rook.pos;
	let rook_to_pos = mov.to.strict_add([-dir.x, -dir.y]);

	if rook_from_pos != rook_to_pos {
		let rook_mov = Move::new(rook_from_pos, rook_to_pos);
		let reg = RegularMoveProp {
			taking_type: TakingType::Walk,
			is_jumping: true,
			en_passant_trail: false,
		};
		let (w, g) = try_valid_regular_move(gamestate, rook_mov, reg, rules)?;
		gamestate = Owned(g);
		win_state = win_state.or(w);
	}

	// #########################
	// # KING MOVE AND LINKING #
	// #########################

	// ensure that the king is still here
	if gamestate
		.board
		.pieces
		.by_id(from_id)
		.is_none_or(|king| king.pos != mov.from)
	{
		return None;
	}

	// move the king
	let reg = RegularMoveProp {
		taking_type: TakingType::Walk,
		is_jumping: true,
		en_passant_trail: false,
	};
	let (w, g) = try_valid_regular_move(gamestate, mov, reg, rules)?;
	let mut gamestate = g;
	win_state = win_state.or(w);

	// place links
	let mut pos = mov.from;
	while pos != mov.to {
		gamestate.board.push_future_link(pos, from_id, false);
		pos = pos.strict_add([dir.x, dir.y]);
	}

	Some((win_state, gamestate))
}

fn do_swap_relocation(board: &mut Board, mov: Move, rules: &RuleSet) {
	board.pieces.swap(mov.from, mov.to);
	if let Some(mut from_inst) = board.pieces.get_mut(mov.from) {
		from_inst.piece_mut().has_moved = true;
		if rules.has(Rule::MovingTogglesVisibility) {
			from_inst.piece_mut().visible ^= true;
		}
	}
	if let Some(mut to_inst) = board.pieces.get_mut(mov.to) {
		to_inst.piece_mut().has_moved = true;
		if rules.has(Rule::MovingTogglesVisibility) {
			to_inst.piece_mut().visible ^= true;
		}
	}
}

// does nothing if there is no piece at `mov.from`
fn maybe_relocate_and_link_regular_move(
	board: &mut Board,
	mov: Move,
	reg: RegularMoveProp,
	rules: &RuleSet,
) {
	let Some(mut from_inst) = board.pieces.get_mut(mov.from) else {
		return;
	};

	// this performs regular relocation
	assert!(
		from_inst.relocate(mov.to),
		"kill should guarantee that mov.to is empty"
	);
	from_inst.piece_mut().has_moved = true;
	if rules.has(Rule::MovingTogglesVisibility) {
		from_inst.piece_mut().visible ^= true;
	}

	let id = from_inst.id();
	link_regular_move(board, mov, id, reg, rules);
}

/// # Assumptions
///
/// - A piece with id `id` exists, which is equal to `piece`
/// - That piece just performed the move `mov`
fn link_regular_move(
	board: &mut Board,
	mov: Move,
	id: usize,
	reg: RegularMoveProp,
	rules: &RuleSet,
) {
	let delta = mov.delta();

	if rules.has(Rule::MovingLeavesBehingLink) {
		board.push_future_link(mov.from, id, false);
	}

	// place en passant link on pawn double move or straights if the rule is enabled
	if (reg.en_passant_trail || rules.has(Rule::EnPassantableStraights))
		&& let Some(dir) = super::get_straight_dir(delta)
	{
		let mut pos = mov.from;
		loop {
			pos = pos.strict_add([dir.x, dir.y]);
			if pos == mov.to {
				break;
			}
			board.push_future_link(pos, id, true);
		}
	}
}

// Note that there are basically no guarantees that any of the attacker information has
// in relation to the board state. For example the attacker might not even exist anymore.
fn try_linked_kill(
	gamestate: Cow<GameState>,
	attacker: PieceInst,
	target_id: usize,
	rules: &RuleSet,
) -> Option<(GameState, WinState)> {
	let target = *gamestate.board.pieces.by_id(target_id)?;

	if !is_piece_takable(attacker, target, rules) {
		return None;
	}

	if let Some((g, w)) = kill_piece(gamestate, attacker.id, target, rules) {
		Some((g, w))
	} else {
		None
	}
}

fn is_piece_takable(attacker: PieceInst, victim: PieceInst, rules: &RuleSet) -> bool {
	(attacker.piece.color != victim.piece.color || rules.has(Rule::TakingOwnPieces))
		&& (!rules.has(Rule::NoTakeSameValue)
			|| attacker.get_value(rules) != victim.get_value(rules))
}

/// # Assumptions
///
/// - a piece with id `victim.id` exists
///
/// (note that a piece with id `attacker_id` may not exist)
///
/// # Invariants
///
/// if `victim` has the pos `X`, and this function was successfull,
/// then the space at `X` will be empty in the returned [`Board`].
#[must_use]
fn kill_piece(
	gamestate: Cow<GameState>,
	attacker_id: usize,
	victim: PieceInst,
	rules: &RuleSet,
) -> Option<(GameState, WinState)> {
	debug_assert!(gamestate.board.pieces.by_id(victim.id).is_some());

	if rules.has(Rule::ImmortalPawns) && victim.piece.kind == PieceKind::Pawn {
		return None;
	}

	let mut attacker_should_die = false;
	if let Some(attacker) = gamestate.board.pieces.by_id(attacker_id) {
		let [a, v] = [*attacker, victim];
		if rules.has(Rule::LethalTakeHigherValue) && a.get_value(rules) < v.get_value(rules) {
			attacker_should_die = true;
		}
		if rules.has(Rule::LethalTakeLowerValue) && a.get_value(rules) > v.get_value(rules) {
			attacker_should_die = true;
		}
	}

	let has_taken_king = victim.get_value(rules) == PieceValue::INFINITY;
	let mut win_state = match (has_taken_king, victim.piece.color) {
		(false, _) => WinState::new(false, false),
		(true, PieceColor::White) => WinState::new(true, false),
		(true, PieceColor::Black) => WinState::new(false, true),
	};

	let mut gamestate = gamestate.into_owned();
	gamestate
		.board
		.pieces
		.by_id_mut(victim.id)
		.expect("victim_id should be the id of a piece on this board")
		.remove();

	if attacker_should_die && let Some(attacker) = gamestate.board.pieces.by_id(attacker_id) {
		// using usize::MAX so that the attacker doesnt have an attacker
		let result = kill_piece(Borrowed(&gamestate), usize::MAX, *attacker, rules);
		// the kill may fail (ex. if the piece is immortal), but this is fine.
		// there are no spaces we need to be empty, so we can just continue if this happens.
		if let Some((new_gamestate, new_win_state)) = result {
			gamestate = new_gamestate;
			win_state = win_state.or(new_win_state);
		}
	}

	Some((gamestate, win_state))
}

/// # Assumptions
///
/// - `piece` is at `mov.from`
fn is_move_between_blocked(board: &Board, mov: Move, piece: Piece, rules: &RuleSet) -> bool {
	get_maybe_between_blocked_positions(piece, mov, rules)
		.into_iter()
		.any(|pos| board.pieces.get(pos).is_some())
}

/// # Assumptions
///
/// - `piece` is at `mov.from`
fn get_maybe_between_blocked_positions(_piece: Piece, mov: Move, _rules: &RuleSet) -> Vec<Pos> {
	let Some(dir) = super::get_straight_dir(mov.delta()) else {
		todo!("between blocked positions not specified for the move: {mov}");
	};

	let mut pos = mov.from;
	let mut positions = Vec::new();
	loop {
		pos = pos.strict_add([dir.x, dir.y]);
		if pos == mov.to {
			break;
		}
		positions.push(pos);
	}
	positions
}

/// # Assumptions
///
/// - `mov` is straight
/// - the piece at `mov.from` has the color `king_color`
/// - `mov.from != mov.to`
fn get_castle_rook<'a>(
	board: &'a Board,
	mov: Move,
	king_color: PieceColor,
	rules: &RuleSet,
) -> Option<&'a PieceInst> {
	// this would cause an infinite loop, which would be annoying to debug
	debug_assert!(mov.delta() != Vector2i::ZERO);

	let dir = super::get_straight_dir(mov.delta()).unwrap();
	let mut pos = mov.from;
	loop {
		pos = pos.add([dir.x, dir.y])?;
		if let Some(inst) = board.pieces.get(pos) {
			return can_castle_with_piece(king_color, inst.piece, rules).then_some(inst);
		}
	}
}

fn can_castle_with_piece(king_color: PieceColor, piece: Piece, rules: &RuleSet) -> bool {
	rules.has(Rule::KingCastleWithAnything)
		|| (piece.color == king_color && piece.kind == PieceKind::Rook && !piece.has_moved)
}
