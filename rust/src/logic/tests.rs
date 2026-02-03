#![cfg(test)]

use crate::logic::{
	ActionResponse, GameState, PlayerColor, Rule, RuleSet,
	board::{Board, Pieces},
	mov::Move,
	piece::{Piece, PieceKind},
	pos::Pos,
};
use rand::SeedableRng as _;
use rand_chacha::ChaCha12Rng;
use std::{
	borrow::Cow::{self, Borrowed},
	str::FromStr as _,
};

// FIXME all the tests in this entire module that check legality, which also depend
// on a specific rule being rolled next, will currently not work correctly,
// becuase the rule reroll only gives the same rule with the same seed, if there are
// also the same number of rules in the game, which may change with updates.

// ####################################
// # ACTION SEQUENCE TESTING FUNCTION #
// ####################################

#[allow(clippy::enum_variant_names)]
#[derive(Debug)]
enum Check {
	Action(PlayerColor, ActionInfo, ActionResponse, bool),
	Fen(&'static str),
	Mate(MateState),
	Check(bool),
	// Some games were played before legality checks were a thing,
	// so i just disable the legality checks as soon as it becomes relevant.
	// The start of these games are still checked though.
	CheckLegality(bool),
}

#[derive(Debug)]
enum ActionInfo {
	Mov(&'static str),
	Reroll(usize, Rule),
	ForceRule(usize, Rule),
	Promote(PieceKind),
}

fn action_sequence(
	(fen, max_reroll, seed, enabled_rules, mut check_legality): (&str, usize, u64, u128, bool),
	rules: &[Rule],
	checks: Box<[Check]>,
) -> GameState {
	let mut gamestate = GameState::new(
		Board::from_pieces(Pieces::from_fen(fen).unwrap()),
		max_reroll,
		RuleSet::from_parts(rules.to_vec(), enabled_rules),
		ChaCha12Rng::seed_from_u64(seed), // this is not mutated by GameState::new
	);

	// seed == 0 is a special case where you don't care about what rules the rng would actually roll
	if seed != 0 {
		// simulate the rule creation to get the same rng state
		// and check whether these rules are correct
		let random_rules = RuleSet::new(rules.len(), &mut gamestate.rng, enabled_rules);
		assert_eq!(random_rules.vec, rules);
	}
	for rule in &gamestate.rules.vec {
		assert!(
			gamestate.rules.is_enabled(*rule),
			"{rule:?} should be enabled, but isn't"
		);
	}

	// the forced rules must be established before they actually get rolled,
	// because a checkmate may depend on a specific rule being rerolled in the next turn
	for check in &checks {
		let Check::Action(_, action, _, should_succeed) = check else {
			continue;
		};
		if !should_succeed {
			continue;
		}
		let ActionInfo::ForceRule(_, rule) = action else {
			continue;
		};
		gamestate.rules.forced_rules.push(*rule);
		assert!(
			gamestate.rules.is_enabled(*rule),
			"{rule:?} should be enabled, but isn't"
		);
	}

	for (i, check) in checks.into_iter().enumerate() {
		match &check {
			Check::Action(color, action, response, should_succeed) => {
				let c = gamestate.get_actionable_player();
				assert_eq!(c, *color, "incorrect color at check {i}");

				match do_action(Borrowed(&gamestate), action, i, check_legality) {
					Some((g, r)) => {
						gamestate = g;
						if !should_succeed {
							panic!("expected {check:?} to fail, but it succeeded at check {i}");
						}
						assert_eq!(r, *response, "incorrect response at check {i}");
					}
					None => {
						if *should_succeed {
							panic!("expected {check:?} to succeed, but it failed at check {i}");
						}
						continue;
					}
				}
			}
			Check::Fen(fen) => {
				assert_eq!(gamestate.board.pieces.to_fen(), *fen);
			}
			Check::Mate(m) => {
				assert_eq!(gamestate.calculate_actionable_mate_state(), *m);
			}
			Check::Check(c) => {
				assert_eq!(gamestate.is_in_check(), *c, "check mismatch");
			}
			Check::CheckLegality(c) => {
				check_legality = *c;
			}
		}
	}
	gamestate
}

fn do_action(
	gamestate: Cow<GameState>,
	action: &ActionInfo,
	i: usize,
	check_legality: bool,
) -> Option<(GameState, ActionResponse)> {
	match action {
		ActionInfo::Mov(mov) => {
			let mov = Move::from_str(mov)
				.unwrap_or_else(|_| panic!("{mov} should be a move at check {i}"));
			let (gamestate, response, _) = super::try_move(gamestate, mov, check_legality)?;
			Some((gamestate, response))
		}
		ActionInfo::Reroll(index, rule) => {
			assert_eq!(super::peek_next_rule(&gamestate), *rule);
			super::try_reroll_rule(gamestate.into_owned(), *index, check_legality)
		}
		ActionInfo::ForceRule(index, rule) => {
			super::try_force_rule(gamestate.into_owned(), *index, *rule, check_legality)
		}
		ActionInfo::Promote(kind) => {
			super::try_promote(gamestate.into_owned(), *kind, check_legality)
		}
	}
}

// ###############
// # CONVENIENCE #
// ###############

use ActionInfo::*;
use ActionResponse::{NewTurn as New, SameTurn as Same};
use Check::{Action as A, Check as C, CheckLegality, Fen as F, Mate as M};
use PieceKind::*;
use PlayerColor::{Black as B, White as W};
use Rule::*;

use super::MateState;

const STANDARD: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

// ################
// # SIMPLE TESTS #
// ################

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
		.map(|p| p.piece())
		.unwrap();
	assert_eq!(piece.kind, expected.kind);
	assert_eq!(piece.color, expected.color);
	assert_eq!(piece.has_moved, expected.has_moved);

	let expected = Piece::black(PieceKind::King);
	let piece = pieces
		.get(Pos::new_const::<4, 7>())
		.map(|p| p.piece())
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
			A(W, Mov("c5c6"), New, false),
			A(W, Mov("c5b6"), New, false),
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
		Box::new([A(W, Mov("b3b5"), New, true), A(B, Mov("c5b4"), New, false)]),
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
			A(W, Mov("d3e5"), New, false), // knight cannot swap, because they have the same value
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
			A(W, Mov("e1c1"), New, false), // pawn is in front of rook, which would castle with king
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
			A(W, Mov("a2b3"), New, false), // pawn cannot take, because nothing is there
			A(W, Mov("a2a3"), New, true),  // pawn can still move normally though
		]),
	);
}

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
			A(W, Promote(Queen), New, false),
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
			A(W, ForceRule(0, BishopOneCardinal), New, false),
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
		gamestate.actions.push(super::Action {
			player: W,
			kind: super::ActionKind::Move {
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

// ##############
// # LONG TESTS #
// ##############

#[test]
fn long_game0() {
	action_sequence(
		(STANDARD, 4, 0, 0xffff, true),
		&[SwapRBMoves, NoTakeSameValue, KingCantTake],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("e7e5"), New, true),
			A(W, Mov("g1f3"), New, true),
			A(B, Mov("d7d6"), Same, true),
			A(B, ForceRule(0, BackwardsPawns), New, true),
			A(W, Mov("f1c4"), New, true),
			A(B, Mov("b8c6"), New, true),
			A(W, Mov("c2c3"), Same, true),
			A(W, ForceRule(2, KingCastleWithAnything), New, true),
			A(B, Mov("f7f5"), New, true),
			A(W, Mov("d2d3"), New, true),
			A(B, Mov("g8f6"), New, true),
			A(W, Mov("e4e3"), New, true),
			A(B, Mov("d6d5"), Same, true),
			A(B, ForceRule(1, ImmortalPawns), New, true),
			A(W, Mov("c4b3"), New, true),
			A(B, Mov("e5e4"), New, true),
			A(W, Mov("f3d4"), Same, true),
			A(W, ForceRule(0, EarlyPromote), New, true),
			A(B, Mov("c6d4"), New, true),
			A(W, Mov("c3d4"), New, true),
			A(B, Mov("f5f4"), New, true),
			A(W, Mov("b1c3"), New, true),
			A(B, Mov("c7c5"), Same, true),
			A(B, ForceRule(0, KingCantTake), New, true),
			A(W, Mov("f2f3"), New, true),
			A(B, Mov("c5c4"), New, true),
			A(W, Mov("b3a4"), Same, true),
			A(W, ForceRule(1, EnPassantableStraights), New, true),
			A(B, Mov("c8d7"), New, true),
			A(W, Mov("d3e4"), New, true),
			A(B, Mov("d5e4"), New, true),
			A(W, Mov("f3e4"), New, true),
			A(B, Mov("d8a5"), Same, true),
			A(B, ForceRule(2, ImmortalPawns), New, true),
			A(W, Mov("b2b4"), New, true),
			A(B, Mov("a5b6"), New, true),
			A(W, Mov("e4e5"), Same, true),
			A(W, ForceRule(1, SwapRBMoves), New, true),
			A(B, Mov("f6g4"), New, true),
			A(W, Mov("d1g4"), New, true),
			A(B, Mov("f4f3"), New, true),
			A(W, Mov("g4d7"), New, true),
			A(B, Mov("e8d7"), New, false),
			F("r3kb1r/pp1!Q2pp/1!q6/4!P3/!B!P!p!P4/2!N1!P!p2/P5PP/R1B1K2R"),
		]),
	);
}

#[test]
fn random_game0() {
	action_sequence(
		(STANDARD, 4, 0, 0xffff, true),
		&[
			EnPassantableStraights,
			BackwardsPawns,
			KingCastleWithAnything,
		],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("f7f6"), New, true),
			F("rnbqkbnr/ppppp1pp/5!p2/8/4!P3/8/PPPP1PPP/RNBQKBNR"),
			A(W, Mov("g1f2"), New, false),
			A(W, Mov("f1c4"), New, true),
			A(B, Mov("f6f7"), Same, true),
			A(B, ForceRule(2, SwapRBMoves), New, true),
			A(W, Mov("c4e4"), New, false),
			F("rnbqkbnr/ppppp!ppp/8/8/2!B1!P3/8/PPPP1PPP/RNBQK1NR"),
			A(W, Mov("c4d4"), New, true),
			A(B, Mov("g7g6"), New, true),
			A(W, Mov("g1f3"), Same, true),
			A(W, ForceRule(1, NoMoveBack), New, true),
			A(B, Mov("h8d4"), New, true),
			F("rnbqkbn1/ppppp!p1p/6!p1/8/3!r!P3/5!N2/PPPP1PPP/RNBQK2R"),
		]),
	);
}

#[test]
fn long_game1() {
	action_sequence(
		// uses old rng system. actual seed was: 0x57e8430b76022a01
		(STANDARD, 5, 0, 0x7ffff, true),
		&[
			LethalTakeHigherValue,
			NoTakeSameValue,
			NoMoveWithPieceInFront,
		],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("e7e5"), New, true),
			A(W, Mov("d2d4"), New, true),
			A(B, Mov("d7d5"), Same, true),
			A(B, ForceRule(2, EarlyPromote), New, true),
			A(W, Mov("d4e5"), New, false),
			A(W, Mov("e4d5"), New, false),
			A(W, Mov("b1c3"), New, true),
			A(B, Mov("g8f6"), New, true),
			A(W, Mov("f2f3"), New, true),
			A(B, Mov("c7c6"), New, true),
			A(W, Mov("g2g4"), Same, true),
			A(W, ForceRule(1, KingCantTake), New, true),
			A(B, Mov("e5d4"), New, true),
			A(W, Mov("d1d4"), New, true),
			A(B, Mov("g7g5"), New, true),
			A(W, Mov("c1g5"), New, true),
			A(B, Mov("c6c5"), Same, true),
			A(B, ForceRule(1, NoTakeSameValue), New, true),
			A(W, Mov("d4f6"), New, true),
			A(B, Mov("d8f6"), New, false),
			A(B, Mov("h8g8"), New, true),
			A(W, Mov("f6f6"), New, false),
			A(W, Mov("f6e5"), New, true),
			A(B, Mov("c8e6"), New, true),
			A(W, Mov("g5d8"), Same, true),
			A(W, ForceRule(1, EnPassantableStraights), New, true),
			A(B, Mov("b8c6"), New, true),
			A(W, Mov("f1b5"), New, true),
			A(B, Mov("d5c4"), New, true),
			A(W, Mov("e5c7"), New, true),
			A(B, Mov("a8d8"), Same, true),
			A(B, ForceRule(0, NoMoveBack), New, true),
			A(W, Mov("c7f4"), New, false),
			A(W, Mov("a1d1"), New, true),
			A(B, Mov("f8d6"), New, true),
			A(W, Mov("c3b5"), New, true),
			A(B, Mov("d8d7"), New, true),
			A(W, Mov("f7f7"), New, false),
			A(W, Mov("b5d6"), Same, true),
			A(W, ForceRule(2, SwapRBMoves), New, true),
			A(B, Mov("e6d6"), New, true),
			A(W, Mov("d1d6"), New, false),
			A(W, Mov("c7b8"), New, true),
			A(B, Mov("c6b8"), New, false),
			A(B, Mov("d6b8"), New, false),
			A(B, Mov("d6h2"), New, false),
			A(B, Mov("d7d8"), New, false),
			A(B, Mov("e8e7"), New, true),
			A(W, Mov("b8g8"), New, true),
			A(B, Mov("d6d1"), Same, true),
			A(B, ForceRule(1, KingCastleWithAnything), New, true),
			A(W, Mov("e1d1"), New, true),
			A(B, Mov("f7f6"), New, true),
			A(W, Mov("g1e2"), New, true),
			A(B, Mov("d7e6"), New, true),
			A(W, Mov("d1b1"), New, false),
			A(W, Mov("d1f1"), Same, true),
			A(W, ForceRule(2, EarlyPromote), New, true),
			A(B, Mov("b7b5"), New, true),
			A(W, Mov("e2c3"), New, true),
			A(B, Mov("a7a6"), New, true),
			A(W, Mov("f1h1"), New, false),
			A(W, Mov("e1d1"), New, true),
			A(B, Mov("c6e5"), Same, true),
			A(B, ForceRule(2, NoTakeSameValue), New, true),
			A(W, Mov("f1e2"), New, true),
			A(B, Mov("f6f5"), New, true),
			A(W, Mov("c3d5"), New, true),
			A(B, Mov("e7d6"), New, true),
			A(W, Mov("g8d8"), Same, true),
			A(W, ForceRule(0, BishopOneCardinal), New, true),
			A(B, Mov("d6c6"), New, true),
			A(W, Mov("d8c7"), New, true),
			CheckLegality(false),
			A(B, Mov("c6e6"), New, true),
			A(W, Mov("c7c6"), New, true),
			F("8/7p/!p1!Q!r4/1!p!p!N!n!p2/4!P1!P1/5!P2/PPP1!K2P/3!R4"),
		]),
	);
}

#[test]
fn long_game2() {
	action_sequence(
		// uses old rng system. actual seed was: 0x95bcf3fbb50ccdaa
		(STANDARD, 5, 0, 0x7ffff, true),
		&[BishopOneCardinal, KingCantTake, LethalTakeHigherValue],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("b7b6"), New, true),
			A(W, Mov("f1c4"), New, true),
			A(B, Mov("c8b7"), Same, true),
			A(B, ForceRule(1, TeleportingKnight), New, true),
			A(W, Mov("d1g4"), New, true),
			A(B, Mov("b8g4"), New, false),
			A(B, Mov("e7e6"), New, true),
			A(W, Mov("d2d3"), New, true),
			A(B, Mov("b8f6"), New, true),
			A(W, Mov("b2b3"), Same, true),
			A(W, ForceRule(2, EarlyPromote), New, true),
			A(B, Mov("h7h5"), New, true),
			A(W, Mov("g4f4"), New, true),
			A(B, Mov("f6e4"), New, false),
			A(B, Mov("g7g5"), New, true),
			A(W, Mov("f4e3"), New, true),
			A(B, Mov("f6g4"), Same, true),
			A(B, ForceRule(1, NoTakeSameValue), New, true),
			A(W, Mov("e3g5"), New, true),
			A(B, Mov("f8c5"), New, true),
			A(W, Mov("c4c5"), New, false),
			A(W, Mov("h2h3"), New, true),
			A(B, Mov("c5f3"), New, false),
			A(B, Mov("g4f3"), New, false),
			A(B, Mov("g4f2"), New, true),
			A(W, Mov("h1h2"), Same, true),
			A(W, ForceRule(2, KingCantTake), New, true),
			A(B, Mov("d8f6"), New, true),
			A(W, Mov("c2c3"), New, true),
			A(B, Mov("f2e4"), New, true),
			A(W, Mov("d3e4"), New, true),
			A(B, Mov("g5f4"), New, false),
			A(B, Mov("f6f2"), Same, true),
			A(B, ForceRule(0, EnPassantableStraights), New, true),
			A(W, Mov("g2f3"), New, false),
			A(W, Mov("e1f2"), New, false),
			A(W, Mov("e1d1"), New, true),
			A(B, Mov("f2g1"), New, true),
			F("r3k1nr/p!bpp1p2/1!p2!p3/2!b3!Q!p/2!B1!P3/1!P!P4!P/P5P!R/RNB!K2!q1"),
			A(W, Mov("d1c2"), New, true),
			A(B, Mov("g1c1"), New, true),
			A(W, Mov("g5c1"), New, false),
			A(W, Mov("c2c1"), New, false),
			A(W, Mov("c2d3"), Same, true),
			A(W, ForceRule(2, BackwardsPawns), New, true),
			A(B, Mov("c1d1"), New, true),
			A(W, Mov("b1d2"), New, true),
			A(B, Mov("b7e4"), New, true),
			A(W, Mov("d3e4"), New, true),
			A(B, Mov("d1a1"), Same, true),
			A(B, ForceRule(2, BishopOneCardinal), New, true),
			A(W, Mov("g2g4"), New, true),
			A(B, Mov("a1g1"), New, true),
			A(W, Mov("d2f3"), New, true),
			A(B, Mov("g1e3"), New, true),
			A(W, Mov("e4e3"), Same, true),
			A(W, ForceRule(0, SwapRBMoves), New, true),
			A(B, Mov("c5g5"), New, true),
			A(W, Mov("h2c7"), New, true),
			A(B, Mov("h5g4"), New, false),
			A(B, Mov("d7d5"), New, true),
			A(W, Mov("c4a4"), New, true),
			A(B, Mov("h8c3"), Same, true),
			A(B, ForceRule(2, BackwardsPawns), New, true),
			A(W, Mov("c7d6"), New, true),
			A(B, Mov("a8c6"), New, true),
			A(W, Mov("a4a7"), New, true),
			A(B, Mov("b6a7"), New, true),
			A(W, Mov("e3d3"), Same, true),
			A(W, ForceRule(1, KingCantTake), New, true),
			A(B, Mov("c6b5"), New, true),
			A(W, Mov("d3e3"), New, true),
			F("4k1n1/!p4p2/3!R!p3/1!r1!p2!b!p/6!P1/1!P!r1!K!N1!P/P7/8"),
			A(B, Mov("g5g4"), New, true),
			A(W, Mov("h3g4"), New, true),
			A(B, Mov("h5g4"), Same, true),
			A(B, ForceRule(0, TeleportingKnight), New, true),
			A(W, Mov("e3f2"), New, true),
			A(B, Mov("c3f3"), New, true),
			A(W, Mov("f2e2"), New, true),
			A(B, Mov("g4g3"), New, true),
			CheckLegality(false),
			A(W, Mov("d6d8"), Same, true),
			A(W, ForceRule(2, EnPassantableStraights), New, true),
			A(B, Mov("e8e7"), New, true),
			A(W, Mov("d8g8"), New, true),
			A(B, Mov("f3f2"), New, true),
			A(W, Mov("e2d3"), New, true),
			A(B, Mov("g3g2"), Same, true),
			A(B, ForceRule(0, SwapRBMoves), New, true),
			A(W, Mov("d3c3"), New, true),
			A(B, Mov("g2g1"), Same, true),
			A(B, Promote(Queen), New, true),
			A(W, Mov("c3b4"), New, true),
			A(B, Mov("g1g8"), New, true),
			A(W, Mov("a2a4"), Same, true),
			A(W, ForceRule(1, LethalTakeHigherValue), New, true),
			A(B, Mov("f2e1"), New, true),
			A(W, Mov("b4b5"), New, true),
			A(B, Mov("g8e8"), New, true),
			A(W, Mov("b5c5"), New, true),
			A(B, Mov("f7f5"), Same, true),
			A(B, ForceRule(0, KingCantTake), New, true),
			A(W, Mov("a4a5"), New, true),
			A(B, Mov("e1e4"), New, true),
			A(W, Mov("a5a6"), New, true),
			A(B, Mov("e8c6"), New, true),
			A(W, Mov("c5c6"), New, false),
			A(W, Mov("c5d4"), Same, true),
			A(W, ForceRule(0, EarlyPromote), Same, true),
			// In the original game, black would have moved here first, and then
			// white would promote, but this was due to rule rerolls incorrectly not
			// checking whether a piece can promote and has since been fixed.
			// This test has swapped the order of these 2 actions to reflect this fix.
			A(W, Promote(Queen), New, true), // white promotes here during black's turn
			A(B, Mov("e4d4"), New, true),
			F("8/!p3!k3/!Q1!q1!p3/3!p1!p2/8/1!P6/8/8"),
		]),
	);
}

#[test]
fn long_game3() {
	action_sequence(
		// uses old rng system. actual seed was: 0x52cac746643f66df
		(STANDARD, 5, 0, 0x7ffff, true),
		&[BackwardsPawns, NoTakeSameValue, KingCantTake],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("e7e5"), New, true),
			A(W, Mov("g1f3"), New, true),
			A(B, Mov("d7d6"), Same, true),
			A(B, ForceRule(2, TeleportingKnight), New, true),
			A(W, Mov("d2d4"), New, true),
			A(B, Mov("e5d4"), New, false),
			A(B, Mov("b8b5"), New, true),
			A(W, Mov("c2c4"), New, true),
			A(B, Mov("b5f4"), New, true),
			A(W, Mov("b1e8"), New, false),
			A(W, Mov("b1g4"), Same, true),
			A(W, ForceRule(2, RankMirroredTakes), New, true),
			A(B, Mov("g8f6"), New, true),
			A(W, Mov("c1e3"), New, true),
			A(B, Mov("c8e6"), New, true),
			A(W, Mov("d1a4"), New, true),
			A(B, Mov("c7c6"), Same, true),
			A(B, ForceRule(0, EarlyPromote), New, true),
			A(W, Mov("a1d1"), New, true),
			A(B, Mov("f4g2"), New, true),
			A(W, Mov("f1g2"), New, false),
			CheckLegality(false),
			A(W, Mov("e1d2"), New, true),
			A(B, Mov("e6d7"), New, true),
			F("r3kb1r/pp1!b1ppp/2!p!p1!n2/4!p3/!Q1!P!P!P1!N1/4!B!N2/PP3P!nP/3!R1B1R"),
		]),
	);
}

#[test]
fn long_game4() {
	action_sequence(
		// uses old rng system. actual seed was: 0xa435778b7b79e4a2
		(STANDARD, 5, 0, 0x7ffff, true),
		&[LethalTakeHigherValue, KingCastleWithAnything, ImmortalPawns],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("d7d5"), New, true),
			A(W, Mov("e4d5"), New, false),
			A(W, Mov("d2d4"), New, true),
			A(B, Mov("c7c5"), Same, true),
			A(B, ForceRule(2, BackwardsPawns), New, true),
			A(W, Mov("d4c5"), New, true),
			A(B, Mov("d5e4"), New, true),
			A(W, Mov("f1b5"), New, true),
			A(B, Mov("b8c6"), New, true),
			A(W, Mov("d1d8"), Same, true),
			A(W, ForceRule(2, EnPassantableStraights), New, true),
			A(B, Mov("e8d8"), New, true),
			A(W, Mov("b1c3"), New, true),
			A(B, Mov("d8f8"), New, true),
			A(W, Mov("e1g1"), New, true),
			A(B, Mov("c6d4"), Same, true),
			A(B, ForceRule(0, NoTakeSameValue), New, true),
			A(W, Mov("b5e2"), New, true),
			A(B, Mov("c8e5"), New, false),
			A(B, Mov("c8f5"), New, true),
			A(W, Mov("c3e4"), New, true),
			A(B, Mov("d4c2"), New, true),
			A(W, Mov("a1b1"), Same, true),
			A(W, ForceRule(2, KingCantTake), New, true),
			A(B, Mov("e8b5"), New, true),
			A(W, Mov("b2b4"), New, true),
			A(B, Mov("a8d8"), New, true),
			A(W, Mov("f1e3"), New, true),
			A(B, Mov("g8f6"), Same, true),
			A(B, ForceRule(1, BackwardsPawns), New, true),
			A(W, Mov("b4b3"), New, true),
			A(B, Mov("c2a3"), New, true),
			A(W, Mov("b1b2"), New, true),
			A(B, Mov("b5d3"), New, true),
			A(W, Mov("c5c4"), Same, true),
			A(W, ForceRule(2, NoMoveWithPieceInFront), New, true),
			A(B, Mov("d3b1"), New, true),
			A(W, Mov("a2b1"), New, false),
			A(W, Mov("b2b1"), New, false),
			F("3!r1!k1r/pp2pppp/5!n2/5!b2/2!P1!N3/!n!P2!N3/P!R2!BPPP/1!bB3!KR"),
			A(W, Mov("e4g5"), New, true),
			A(B, Mov("g7g6"), New, true),
			A(W, Mov("g5h7"), New, false),
			A(W, Mov("b3b4"), New, true),
			A(B, Mov("a3c4"), New, false),
			A(B, Mov("f6h7"), New, false),
			A(B, Mov("b1e4"), Same, true),
			A(B, ForceRule(1, SwapRBMoves), New, true),
			A(W, Mov("f2f4"), New, true),
			A(B, Mov("h7h6"), New, true),
			A(W, Mov("h2h4"), New, true),
			A(B, Mov("d8b6"), New, true),
			A(W, Mov("b2a3"), Same, true),
			A(W, ForceRule(1, MovingTogglesVisibility), New, true),
			A(B, Mov("b6b4"), New, true),
			A(W, Mov("a3a7"), New, true),
			A(B, Mov("b4c4"), New, true),
			A(W, Mov("a7a8"), New, true),
			A(B, Mov("f8g7"), New, false),
			A(B, Mov("c4c8"), Same, true),
			A(B, ForceRule(2, KingCastleWithAnything), New, true),
			A(W, Mov("a8f8"), New, false),
			A(W, Mov("c1a3"), New, true),
			A(B, Mov("b7b5"), New, true),
			A(W, Mov("g5f3"), New, true),
			A(B, Mov("e4a8"), New, true),
			A(W, Mov("e2b5"), Same, true),
			A(W, ForceRule(1, NoMoveBack), New, true),
			A(B, Mov("c8c1"), New, true),
			A(W, Mov("g1f2"), New, true),
			A(B, Mov("f6e4"), New, true),
			A(W, Mov("f2e2"), New, true),
			A(B, Mov("e4g3"), Same, true),
			A(B, ForceRule(2, KingCantTake), New, true),
			A(W, Mov("e2d2"), New, true),
			A(B, Mov("g3h1"), New, true),
			A(W, Mov("f3e5"), New, true),
			A(B, Mov("f8g7"), New, true),
			A(W, Mov("g2g4"), Same, true),
			A(W, ForceRule(0, LethalTakeHigherValue), New, true),
			A(B, Mov("h8d8"), New, true),
			A(W, Mov("d2c3"), New, true),
			A(B, Mov("f7f6"), New, true),
			A(W, Mov("g4f5"), New, true),
			A(B, Mov("f6e5"), Same, true),
			A(B, ForceRule(1, BishopOneCardinal), New, true),
			A(W, Mov("a3c1"), New, true),
			A(B, Mov("d8d3"), New, true),
			A(W, Mov("b5d3"), New, true),
			A(B, Mov("e7e5"), New, true),
			A(W, Mov("f4e5"), Same, true),
			CheckLegality(false),
			A(W, ForceRule(1, RankMirroredTakes), New, true),
			A(B, Mov("g7h7"), New, true),
			A(W, Mov("e5e6"), New, true),
			A(B, Mov("h1f2"), New, true),
			A(W, Mov("e6f7"), New, true),
			F("?!b7/7!k/6!p!p/8/7!P/2!K1!N3/P7/8"),
			A(B, Mov("g6g5"), Same, true),
			A(B, ForceRule(2, LethalTakeLowerValue), New, true),
			A(W, Mov("c3d3"), New, true),
			A(B, Mov("g5h4"), New, true),
			A(W, Mov("e3f1"), New, true),
			A(B, Mov("h7g7"), New, true),
			A(W, Mov("a2a4"), Same, true),
			A(W, ForceRule(0, MovingTogglesVisibility), New, true),
			A(B, Mov("g7f6"), New, true),
			A(W, Mov("f1d2"), New, true),
			A(B, Mov("f6g5"), New, true),
			A(W, Mov("a4a5"), New, true),
			A(B, Mov("g5g4"), Same, true),
			A(B, ForceRule(0, TakingSwaps), New, true),
			A(W, Mov("d2b3"), New, true),
			F("?!b7/8/7!p/?!P7/6?!k!p/1?!N1!K4/8/8"),
			A(B, Mov("h4h3"), New, true),
			A(W, Mov("a5a6"), New, true),
			A(B, Mov("h3h2"), New, true),
			A(W, Mov("b3a1"), Same, true),
			A(W, ForceRule(1, FileMirroredTakes), New, true),
			F("8/8/?!P6!p/8/6?!k1/3!K4/7!p/?!N7"),
			A(B, Mov("h2h1"), Same, true),
			// in the original game, the knight at a1 got killed here,
			// but this has since been fixed, and these FENs were adjusted
			F("8/8/?!P6!p/8/6?!k1/3!K4/8/?!N6!p"),
			A(B, Promote(Queen), New, true),
			A(W, Mov("a6a7"), New, true),
			A(B, Mov("h6h5"), New, true),
			A(W, Mov("a7a8"), Same, true),
			A(W, Promote(Queen), New, true),
			A(B, Mov("h1a8"), Same, true),
			A(B, ForceRule(1, RankMirroredTakes), New, true),
			A(W, Mov("h1g1"), New, true),
			A(B, Mov("a8g8"), New, true),
			A(W, Mov("d3e4"), New, true),
			A(B, Mov("g8d8"), New, true),
			A(W, Mov("e4e5"), Same, true),
			A(W, ForceRule(2, NoMoveBack), New, true),
			A(B, Mov("d8d6"), New, true),
			A(W, Mov("e5d6"), New, true),
			A(B, Mov("e5d4"), New, true),
			A(W, Mov("d6e7"), New, true),
			A(B, Mov("d4e4"), Same, true),
			A(B, ForceRule(0, EnPassantableStraights), New, true),
			A(W, Mov("e7f7"), New, true),
			A(B, Mov("e4c2"), New, true),
			A(W, Mov("f7f8"), New, true),
			A(B, Mov("c2c1"), New, true),
			A(W, Mov("f8g8"), Same, true),
			A(W, ForceRule(1, NoMoveWithPieceInFront), New, true),
			A(B, Mov("h5h4"), New, true),
			A(W, Mov("g8f8"), New, true),
			A(B, Mov("h4h3"), New, true),
			A(W, Mov("f8g8"), New, true),
			A(B, Mov("h3h2"), Same, true),
			A(B, ForceRule(2, NoTakeSameValue), New, true),
			A(W, Mov("g8g7"), New, true),
			A(B, Mov("h2h1"), Same, true),
			A(B, Promote(Queen), New, true),
			A(W, Mov("g7f6"), New, true),
			A(B, Mov("h1f3"), New, true),
			A(W, Mov("f6g5"), Same, true),
			A(W, ForceRule(2, MovingTogglesVisibility), New, true),
			A(B, Mov("g4g5"), New, true),
			F("8/8/8/6!k1/8/5!q2/8/?!N1!q5"),
		]),
	);
}

#[test]
fn random_game1() {
	action_sequence(
		(STANDARD, 3, 0x8bdb2c9d37fa4a9c, 0x7ffff, true),
		&[SwapRBMoves, LethalTakeHigherValue, EarlyPromote],
		Box::new([
			A(W, Mov("e2e4"), New, true),
			A(B, Mov("e7e5"), Same, true),
			A(B, Reroll(0, TeleportingKnight), New, true),
			A(W, Mov("g1c4"), New, true),
			A(B, Mov("d7d5"), New, true),
			A(W, Mov("c4e5"), New, false),
			A(W, Mov("d2d4"), Same, true),
			A(W, Reroll(0, TakingSwaps), New, true),
			A(B, Mov("d5c4"), New, true),
			A(W, Mov("d4e5"), New, true),
			A(B, Mov("d4d3"), Same, true),
			A(B, Promote(Queen), Same, true),
			A(B, Reroll(0, BishopOneCardinal), New, true),
			A(W, Mov("c2d3"), New, true),
			A(B, Mov("c4c3"), Same, true),
			A(B, Promote(Knight), New, true),
			A(W, Mov("e5e6"), Same, true),
			A(W, Promote(Knight), Same, true),
			A(W, Reroll(1, BackwardsPawns), New, true),
			A(B, Mov("c3d1"), New, true),
			A(W, Mov("e6d8"), New, true),
			A(B, Mov("f8e7"), Same, true),
			A(B, Reroll(1, TakingOwnPieces), New, true),
			A(W, Mov("f1c4"), New, true),
			A(B, Mov("e7e8"), New, false),
			A(B, Mov("c8d8"), New, true),
			A(W, Mov("e1g1"), Same, true),
			A(W, Reroll(2, KingCastleWithAnything), New, true),
			A(B, Mov("e8g8"), New, true),
			A(W, Mov("f1f2"), New, true),
			A(B, Mov("b8c6"), Same, true),
			A(B, Reroll(0, TakingSwaps), New, true),
			A(W, Mov("e4d5"), New, true),
			A(B, Mov("e7g5"), New, true),
			A(W, Mov("f2b2"), Same, true),
			A(W, Reroll(2, RankMirroredTakes), New, false),
			C(false),
			M(MateState::None),
			A(W, Reroll(0, RankMirroredTakes), New, true),
			C(false),
			A(B, Mov("g8e8"), New, true),
			C(true),
			M(MateState::None),
			A(W, Mov("g1f1"), New, false),
			A(W, Mov("g1h2"), New, false),
			A(W, Mov("g1f2"), New, false),
			A(W, Mov("g1e1"), New, true),
			C(false),
			A(B, Mov("c6d4"), Same, true),
			A(B, Reroll(1, NoMoveWithPieceInFront), New, true),
			A(W, Mov("c4f7"), New, true),
			C(false),
			F("r2!b!k!n1r/ppp2!Bpp/8/6!b1/3!n!N3/8/P!R3!PPP/RNB1!K!n2"),
			A(B, Mov("c7c5"), New, true),
			A(W, Mov("c1g5"), Same, true),
			A(W, Reroll(1, KingCantTake), New, true),
			F("r2!b!k!n1r/pp3!Bpp/8/2!p3!B1/3!n!N3/8/P!R3!PPP/RN2!K!n2"),
			C(true),
			M(MateState::Checkmate),
		]),
	);
}
