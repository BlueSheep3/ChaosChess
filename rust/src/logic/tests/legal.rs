// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

//! These tests mostly concern themselves with the legality of a move,
//! but these will of course require these moves to be valid,
//! and the valid module also has some stray tests of legality.
//! This means anything related to check, checkmate, stalemate,
//! and whether a single move is legal (meaning you could do it in normal gameplay).

use super::prelude::*;

#[test]
fn backrank_checkmate() {
	action_sequence(
		("k7/pp6/8/8/8/8/8/7R", 5, 0, 1, true),
		&[],
		Box::new([
			A(W, Mov("h1h8"), New, true), // move rook to last rank
			M(MateState::Checkmate),
		]),
	);
}

#[test]
fn boxed_in_stalemate_or_checkmate() {
	// if the king is boxed in and can't move, it's a stalemate
	action_sequence(
		("Kp6/PP6/8/8/8/8/8/7k", 5, 0, 1, true),
		&[ImmortalPawns],
		Box::new([
			C(false), // the king is not being attacked by anything
			M(MateState::Stalemate),
		]),
	);

	// however, if there is a knight, which could attack it, it's a checkmate
	action_sequence(
		("Kp6/PP6/1n6/8/8/8/8/7k", 5, 0, 1, true),
		&[ImmortalPawns],
		Box::new([
			C(true), // the knight could attack the king
			M(MateState::Checkmate),
		]),
	);
}

#[test]
fn checkmate_due_to_forced_promotion() {
	action_sequence(
		("7!r/!P7/8/8/8/8/PP6/!K!P6", 5, 0, 0x7ffff, true),
		&[RankMirroredTakes, ImmortalPawns],
		Box::new([
			// despite ImmortalPawns, the pawn cannot block the attack,
			// because it will be forced to promote
			M(MateState::Checkmate),
		]),
	);

	action_sequence(
		("7!r/!P7/8/8/8/8/PP6/!K!P6", 5, 0, 0x7ffff, true),
		&[RankMirroredTakes, NoTakeSameValue],
		Box::new([
			M(MateState::None),
			A(W, Mov("a7a8"), Same, true), // move pawn to promotion rank
			// you cannot promote to queen because the rook would still be able to take
			A(W, Promote(Queen), Same, false),
			// promoting to rook will block the attack due to NoTakeSameValue
			A(W, Promote(Rook), New, true),
		]),
	);
}

#[test]
fn no_check_due_to_reroll() {
	// i think the behaviour showcased in this test is a little unintuitive,
	// but im not sure how to make this follow intuition.
	// something about allowing doing nothing for a reroll, but only for being in check?
	// just know that, at some point, you might not want this test to pass anymore.

	action_sequence(
		// note that max_reroll is 1
		("r7/8/8/8/8/8/7P/7!K", 1, 0, 0xffff, true),
		&[ImmortalPawns, SwapRBMoves, KingCantTake], // only SwapRBMoves is relevant
		Box::new([
			// the king is not in check because white will reroll after this move,
			// which means they can remove SwapRBMoves, even if they don't move away
			C(false),
			A(W, Mov("h2h4"), Same, true), // idle move
			// rerolling a different rule is illegal
			A(W, ForceRule(0, BishopOneCardinal), Same, false),
			A(W, ForceRule(1, BishopOneCardinal), New, true),
		]),
	);

	action_sequence(
		// note that max_reroll is now 5
		("r7/8/8/8/8/8/7P/7!K", 5, 0, 0xffff, true),
		&[ImmortalPawns, SwapRBMoves, KingCantTake], // only SwapRBMoves is relevant
		Box::new([
			// now white cannot reroll immediately after the move, so they are in check
			C(true),
			A(W, Mov("h2h4"), Same, false), // the idle move is now illegal
		]),
	);
}

#[test]
fn stalemate_while_in_check_via_double_move() {
	use crate::logic::{Action, ActionKind, GameState, RuleSet};
	use rand::SeedableRng as _;
	use rand_chacha::ChaCha12Rng;

	// the king is surrounded by the rook's attacks.
	// the rook on a4 has the king in sight.
	// however, this is a stalemate, not a checkmate, because white has 2 moves
	// this turn, meaning they could move the pawn up by 1, blocking the rook,
	// which then puts them into a situation where it would clearly be stalemate.

	// the first iteration of this loop also shows that you can temporarily
	// walk into check to then would out of check in your next move.
	// because of that it's neither stalemate nor checkmate

	for (fen, mate) in [
		("5r2/8/8/7r/r3K3/3!P3r/8/8", MateState::None),
		("2rr1rr1/8/7r/7r/r3K3/3!P3r/7r/8", MateState::Stalemate),
	] {
		let mut gamestate = GameState::new(
			Board::from_pieces(Pieces::from_fen(fen).unwrap()),
			5,
			RuleSet::from_parts(Vec::new(), 0xff),
			ChaCha12Rng::seed_from_u64(0),
		);
		gamestate.actions.push(Action {
			player: W,
			kind: ActionKind::Move {
				added_on_turn_start: false,
			},
		});
		assert!(gamestate.is_in_check());
		assert_eq!(gamestate.calculate_actionable_mate_state(), mate);
	}
}

#[test]
fn minmax_cant_do_losing_moves() {
	// The minmax algorithm used for calculating whether you are in
	// check/checkmate/stalemate goes through all legal moves that do not lose.
	// This test ensures that these moves must not lose.
	action_sequence(
		(STANDARD, 5, 0, 0xf702c, true),
		&[TakingOwnPieces, RankMirroredTakes],
		Box::new([
			// black can take their own king to take white's king as well.
			// this is neither check nor checkmate though, because taking your
			// own king would make you lose, so it isn't considered for the minmax algorithm
			C(false),
			M(MateState::None),
			// the sequence described above is valid though, just not legal
			CheckLegality(false),
			A(W, Mov("a2a3"), New, true), // idle move
			A(B, Mov("d8e8"), New, true), // queen takes both kings
			F("rnb1!qbnr/pppppppp/8/8/8/!P7/1PPPPPPP/RNBQ1BNR"),
		]),
	);
}

// TODO test that when rerolling into a stalemate,
// it will try exactly twice to reroll that rule again.
// UPDATE Turns out this is actually not (realistically) possible.
// If you do not consider this special case during legality checks
// (or only until a specific depth), then these legality checks will sometimes
// give incorrect results. If you do consider this special case, then this
// can lead to a stackoverflow if you have a max_reroll_counter of 1.
// Alternatively, if you have the rule that, when taking something, the
// victim gets to reroll one rule, you get a stack as deep as the chains
// of consequetive takes go. Considering that both players could often
// just trade a bunch of pieces with their queens (in a bunch of slightly different ways),
// this leads to WAY too many moves to check and will almost certainly freeze the game.
