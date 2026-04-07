// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

//! These tests mostly concern themselves with the validity of a move,
//! but they might still check legality, simply because that sequence
//! of moves happens to be legal.

use super::prelude::*;
use crate::logic::mov::{MoveProp, RegularMoveProp, TakingType};

#[test]
fn standard_pieces_fen() {
	let board = Board::new_standard();
	let fen = board.pieces.to_fen();
	assert_eq!(fen, STANDARD);
}

#[test]
fn pieces_parse_fen() {
	let fen = "rnbqkbnr/pppppppp/8/8/4!P3/8/PPPP1PPP/RNBQKBNR";
	let pieces = Pieces::from_fen(fen).unwrap();

	let mut expected = Piece::white(PieceKind::Pawn);
	expected.has_moved = true;
	let piece = pieces
		.get(Pos::new_const::<4, 3>())
		.map(|p| p.piece)
		.unwrap();
	assert_eq!(piece.kind, expected.kind);
	assert_eq!(piece.color, expected.color);
	assert_eq!(piece.has_moved, expected.has_moved);

	let expected = Piece::black(PieceKind::King);
	let piece = pieces
		.get(Pos::new_const::<4, 7>())
		.map(|p| p.piece)
		.unwrap();
	assert_eq!(piece.kind, expected.kind);
	assert_eq!(piece.color, expected.color);
	assert_eq!(piece.has_moved, expected.has_moved);
}

#[test]
fn basic_pawn_moves() {
	action_sequence(
		(STANDARD, 4, 0, 1, true),
		&[],
		Box::new([
			A(W, Mov("d2d4"), New, true),
			A(B, Mov("c7c5"), New, true),
			A(W, Mov("d4c5"), New, true),
			A(B, Mov("b8c6"), New, true),
			A(W, Mov("c5c6"), Same, false),
			A(W, Mov("c5b6"), Same, false),
		]),
	);
}

#[test]
fn standard_to_en_passant_and_castle() {
	action_sequence(
		(STANDARD, 4, 0, 1, true),
		&[],
		Box::new([
			A(W, Mov("c2c4"), New, true), // start pawns advanture
			A(B, Mov("g7g6"), New, true), // move pawn out of way of bishop
			A(W, Mov("c4c5"), New, true), // continue pawns adventure
			A(B, Mov("f8g7"), New, true), // move bishop out of the way of castle
			A(W, Mov("h2h3"), New, true), // waiting...
			A(B, Mov("d7d5"), New, true), // black pawn in position
			A(W, Mov("c5d6"), New, true), // ### en passant move ###
			A(B, Mov("g8f6"), New, true), // move knight out of the way of castle
			A(W, Mov("b1a3"), New, true), // waiting...
			A(B, Mov("e8g8"), New, true), // ### castle move ###
			F("rnbq1!r!k1/ppp1pp!bp/3!P1!n!p1/8/8/!N6!P/PP1PPPP1/R1BQKBNR"),
		]),
	);
}

#[test]
fn immortal_en_passant() {
	action_sequence(
		("8/8/8/2p5/8/1P6/8/8", 4, 0, 1, true),
		&[],
		Box::new([A(W, Mov("b3b5"), New, true), A(B, Mov("c5b4"), New, true)]),
	);
	action_sequence(
		("8/8/8/2p5/8/1P6/8/8", 4, 0, 1, true),
		&[ImmortalPawns],
		Box::new([A(W, Mov("b3b5"), New, true), A(B, Mov("c5b4"), Same, false)]),
	);
}

#[test]
fn long_castle() {
	action_sequence(
		("8/8/8/K6R/8/8/8/8", 4, 0, 1, true),
		&[],
		Box::new([
			A(W, Mov("a5c5"), New, true), //
			F("8/8/8/1!R!K5/8/8/8/8"),    //
		]),
	);
}

#[test]
fn short_castle() {
	action_sequence(
		("8/8/8/K1R5/8/8/8/8", 4, 0, 1, true),
		&[],
		Box::new([
			A(W, Mov("a5c5"), New, true), //
			F("8/8/8/1!R!K5/8/8/8/8"),    //
		]),
	);
}

#[test]
fn very_short_castle() {
	action_sequence(
		("8/8/8/KR6/8/8/8/8", 4, 0, 1, true),
		&[],
		Box::new([
			A(W, Mov("a5c5"), New, true), //
			F("8/8/8/1R!K5/8/8/8/8"),     //
		]),
	);
}

#[test]
fn cant_take_castle() {
	action_sequence(
		("8/8/8/8/8/8/5!k2/R3K3", 4, 0, 1, false),
		&[],
		Box::new([
			A(W, Mov("e1c1"), New, true),
			A(B, Mov("f2e1"), New, true),
			F("8/8/8/8/8/8/8/3!R!k3"),
		]),
	);
	action_sequence(
		("8/8/8/8/8/8/5!k2/R3K3", 4, 0, 1 << 4, false),
		&[NoTakeSameValue],
		Box::new([
			A(W, Mov("e1c1"), New, true),
			A(B, Mov("f2e1"), New, true),
			F("8/8/8/8/8/8/8/2!K!R!k3"),
		]),
	);
}

#[test]
fn knight_straight_jumping_teleport() {
	action_sequence(
		("7k/4n3/5R2/8/8/2N2P4/6K1/8", 5, 0, 1 << 13, true),
		&[TeleportingKnight],
		Box::new([
			A(W, Mov("c3g3"), New, true), // knight through pawn to the right
			A(B, Mov("e7g5"), New, true), // knight diagonally through rook
		]),
	);
}

#[test]
fn en_passant_trail_during_castle() {
	action_sequence(
		("8/8/8/8/8/8/!p7/R3K3", 5, 0, 1 << 7, true),
		&[EnPassantableStraights],
		Box::new([
			A(W, Mov("e1c1"), New, true),  // castle queen side
			A(B, Mov("a2b1"), Same, true), // en passant the rook
			A(B, Promote(Knight), New, true),
			F("8/8/8/8/8/8/8/1!n!K5"),
		]),
	);
}

#[test]
fn swap_rule_and_en_passant() {
	action_sequence(
		("r7/8/1p6/8/8/8/8/R7", 5, 0, 0xffff, true),
		&[TakingSwaps, EnPassantableStraights],
		Box::new([
			A(W, Mov("a1a8"), New, true), // white rook swaps with black rook
			F("!R7/8/1p6/8/8/8/8/!r7"),
			A(B, Mov("b6a5"), New, true), // black pawn en passants white rook
			F("8/8/8/!p7/8/8/8/!r7"),
		]),
	);
}

#[test]
fn cant_swap_take_if_same_value() {
	action_sequence(
		("8/8/8/4!b3/8/3N4/8/8", 5, 0, 1 << 14, true),
		&[TakingSwaps],
		Box::new([
			A(W, Mov("d3e5"), New, true), // knight can swap with bishop
			F("8/8/8/4!N3/8/3!b4/8/8"),
		]),
	);
	action_sequence(
		("8/8/8/4!b3/8/3N4/8/8", 5, 0, 0xffff, true),
		&[TakingSwaps, NoTakeSameValue],
		Box::new([
			A(W, Mov("d3e5"), Same, false), // knight cannot swap, because they have the same value
		]),
	);
}

#[test]
fn promote_during_opponents_turn() {
	action_sequence(
		("8/1p6/8/8/8/8/8/1R6", 1, 0, 0xffff, true),
		&[TakingSwaps],
		Box::new([
			A(W, Mov("b1b7"), Same, true),    // rook swaps with pawn
			A(B, Promote(Queen), Same, true), // still white's turn, but black gets to promote
			A(W, ForceRule(0, NoTakeSameValue), New, true),
			F("8/1!R6/8/8/8/8/8/1!q6"),
			A(B, Mov("b1b7"), Same, true), // now it's actually black's turn
			F("8/1!q6/8/8/8/8/8/8"),
		]),
	);
}

#[test]
fn intimidated_castle() {
	action_sequence(
		("p7/8/8/8/4P3/8/PPPP1PPP/R3K3", 5, 0, 0x840, true),
		&[NoMoveWithPieceInFront],
		Box::new([
			A(W, Mov("e1c1"), Same, false), // pawn is in front of rook, which would castle with king
			A(W, Mov("a2a3"), New, true),
			A(B, Mov("a8a7"), New, true),
			A(W, Mov("e1c1"), New, true), // now that the a2 pawn is gone, you can castle
			F("8/!p7/8/8/4P3/!P7/1PPP1PPP/2!K!R4"),
		]),
	);
	action_sequence(
		("p7/8/8/8/4P3/8/PPPP1PPP/3RK3", 5, 0, 0x840, true),
		&[NoMoveWithPieceInFront],
		Box::new([
			A(W, Mov("e1c1"), New, true), // the rook doesnt have to move for this castle, so it works
			F("p7/8/8/8/4P3/8/PPPP1PPP/2!KR4"), // notice that the rook has not moved
		]),
	);
}

#[test]
fn double_mirrored() {
	action_sequence(
		("r6r/8/8/8/8/8/1B6/r6r", 5, 0, 0xf0000, true),
		&[RankMirroredTakes, FileMirroredTakes],
		Box::new([
			A(W, Mov("b2a1"), New, true),
			// the rook in the top right does not get killed,
			// because the mirrored takes don't also get mirrored
			F("7r/8/8/8/8/8/8/!B7"),
		]),
	);
}

#[test]
fn mirrored_pawn_take() {
	action_sequence(
		("7p/Q7/Q7/8/8/8/8/1P6", 5, 0, 0xff000, true),
		&[RankMirroredTakes, TakingOwnPieces],
		Box::new([
			A(W, Mov("b1a2"), New, true), // pawn takes queen mirrored without anything being at a2
			F("7p/8/Q7/8/8/8/!P7/8"),
			A(B, Mov("h8h7"), New, true),
			A(W, Mov("a2a3"), New, true), // a walk should not take anything
			F("8/7!p/Q7/8/8/!P7/8/8"),
		]),
	);
}

#[test]
fn mirrored_punching_down() {
	// TODO decide whether the pawn should die here
	// the rule says "when taking a piece ..." and a mirror take doesn't really take
	// it, it just gets killed, so the pawn shouldn't be killed here.
	// if you want it to die here, you can either reword the rule, or decide that
	// a mirror take is an actual take.
	// (it's unclear right now whether it is an actual take)
	action_sequence(
		("8/q7/8/8/8/8/8/1P6", 5, 0, 0x20f00, true),
		&[RankMirroredTakes, LethalTakeHigherValue],
		Box::new([
			A(W, Mov("b1a2"), New, true), // should the pawn die due to this take?
			F("8/8/8/8/8/8/8/8"),
		]),
	);
}

#[test]
fn deterministic_multi_promotion() {
	// promotion order is: left to right, bottom to top
	action_sequence(
		("P6P/4P3/8/8/8/8/8/pppppppp", 5, 0, 1, false),
		&[],
		Box::new([
			A(W, Mov("e7e8"), Same, true),
			A(B, Promote(Rook), Same, true),   // pawn on a1
			A(B, Promote(Knight), Same, true), // pawn on b1
			A(B, Promote(Bishop), Same, true), // pawn on c1
			A(B, Promote(Queen), Same, true),  // pawn on d1
			F("P3!P2P/8/8/8/8/8/8/rnbqpppp"),
			A(B, Promote(Rook), Same, true),   // pawn on e1
			A(B, Promote(Knight), Same, true), // pawn on f1
			A(B, Promote(Bishop), Same, true), // pawn on g1
			A(B, Promote(Queen), Same, true),  // pawn on h1
			F("P3!P2P/8/8/8/8/8/8/rnbqrnbq"),
			A(W, Promote(Queen), Same, true),  // pawn on a8
			A(W, Promote(Bishop), Same, true), // pawn on e8
			A(W, Promote(Knight), New, true),  // pawn on h8
			F("Q3!B2N/8/8/8/8/8/8/rnbqrnbq"),
		]),
	);
}

#[test]
fn promote_immediately_after_reroll() {
	action_sequence(
		("8/8/8/8/r7/7!p/P7/8", 1, 0, 0xfff, false),
		&[ImmortalPawns],
		Box::new([
			A(W, Mov("a2a3"), Same, true), // the black pawn cannot promote yet
			A(W, ForceRule(0, EarlyPromote), Same, true), // allows the black pawn to promote
			A(B, Promote(Knight), New, true), // promotes immediately after
			F("8/8/8/8/r7/!P6!n/8/8"),
		]),
	);
}

#[test]
fn pawns_cannot_take_empty_during_swap_rule() {
	action_sequence(
		("8/8/8/8/8/8/P7/8", 5, 0, 1 << 14, false),
		&[TakingSwaps],
		Box::new([
			A(W, Mov("a2b3"), Same, false), // pawn cannot take, because nothing is there
			A(W, Mov("a2a3"), New, true),   // pawn can still move normally though
		]),
	);
}

#[test]
fn reroll_nothing_rule_failsafe() {
	let gamestate = action_sequence(
		(
			STANDARD,
			1,
			0x3f9b830, // this actually checks whether the random calls are correct
			1 << TwoMoreRules.id() | 1 << KingQueenSwapValue.id() | 1 << JumpingRooks.id(),
			false,
		),
		&[KingQueenSwapValue, JumpingRooks],
		Box::new([
			A(W, Mov("a2a3"), Same, true),
			A(W, Reroll(0, TwoMoreRules), New, true),
		]),
	);
	// Nothing shows up as one of the rules as a failsafe, despite not being enabled
	assert_eq!(
		gamestate.rules.vec,
		vec![TwoMoreRules, JumpingRooks, KingQueenSwapValue, Nothing],
	);
}

#[test]
fn move_prop_priority() {
	let mut move_props = [
		MoveProp::walk(true),
		MoveProp::walk(false),
		MoveProp::walk_en_passant_trail(false),
		MoveProp::walk_en_passant_trail(true),
		MoveProp::take(false),
		MoveProp::take(true),
		MoveProp::Castle,
		MoveProp::en_passant(true),
		MoveProp::en_passant(false),
		MoveProp::Regular(RegularMoveProp {
			taking_type: TakingType::Take {
				can_en_passant: true,
			},
			is_jumping: false,
			en_passant_trail: true,
		}),
		MoveProp::Regular(RegularMoveProp {
			taking_type: TakingType::Take {
				can_en_passant: false,
			},
			is_jumping: true,
			en_passant_trail: true,
		}),
	];
	let expected = [
		MoveProp::Castle,
		MoveProp::en_passant(true),
		MoveProp::en_passant(false),
		MoveProp::Regular(RegularMoveProp {
			taking_type: TakingType::Take {
				can_en_passant: true,
			},
			is_jumping: false,
			en_passant_trail: true,
		}),
		MoveProp::take(true),
		MoveProp::Regular(RegularMoveProp {
			taking_type: TakingType::Take {
				can_en_passant: false,
			},
			is_jumping: true,
			en_passant_trail: true,
		}),
		MoveProp::take(false),
		MoveProp::walk(true),
		MoveProp::walk_en_passant_trail(true),
		MoveProp::walk(false),
		MoveProp::walk_en_passant_trail(false),
	];
	move_props.sort();
	assert_eq!(move_props, expected);
}

#[test]
fn rank_pawn_equal_value() {
	action_sequence(
		("8/3p4/4!N3/!p4n!Pr/p!P6/1P6/8/8", 9, 0, 0x7bfbdbfff, false),
		&[PawnRankValueMoves, NoTakeSameValue, MovingLeavesBehingLink],
		Box::new([
			A(W, Mov("b4a5"), Same, false), // both pawns are on rank 4
			A(W, Mov("b3a4"), New, true),   // white pawn rank 3, black pawn rank 5
			A(B, Mov("h5h8"), New, true),   // black moves rook, leaving behind link
			A(W, Mov("g5h5"), New, true),   // tries to take rook using rook move
			A(B, Mov("h8a8"), New, true),   // rook still exists, because they were same value
			A(W, Mov("e6f8"), New, true),   // leaves behind link
			A(B, Mov("d7e6"), New, true),   // starting rank is important not end rank
		]),
	);
}

#[test]
fn knight_taking_like_a_bishop() {
	action_sequence(
		("1p6/8/8/8/8/8/7N/7P", 5, 0, 0x7bfbdbfff, false),
		&[CopyMovesFromBehind, PawnForwardRookTake, SwapRBMoves],
		Box::new([
			// knight copies pawn, which can take like rook, which moves like bishop
			A(W, Mov("h2b8"), New, true),
		]),
	);
}
