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
use std::str::FromStr as _;

// ####################################
// # ACTION SEQUENCE TESTING FUNCTION #
// ####################################

enum Check {
	Action(PlayerColor, ActionInfo, ActionResponse),
	Fen(&'static str),
}

enum ActionInfo {
	Mov(&'static str),
	IllegalMov(&'static str),
	#[allow(dead_code)]
	Reroll(usize),
	ForceRule(usize, Rule),
	Promote(PieceKind),
}

fn action_sequence(
	(fen, max_reroll, seed, check_legality): (&str, usize, u64, bool),
	rules: &[Rule],
	checks: Box<[Check]>,
) -> GameState {
	let mut gamestate = GameState::new(
		Board::from_pieces(Pieces::from_fen(fen).unwrap()),
		max_reroll,
		RuleSet::from_vec(rules.to_vec()),
		ChaCha12Rng::seed_from_u64(seed),
	);
	gamestate.check_legality = check_legality;

	for (i, check) in checks.into_iter().enumerate() {
		match check {
			Check::Action(color, action, response) => {
				let c = gamestate.get_actionable_player();
				assert_eq!(c, color, "incorrect color at check {i}");

				if let Some(r) = do_action(&mut gamestate, action, i) {
					assert_eq!(r, response, "incorrect response at check {i}");
				}
			}
			Check::Fen(fen) => {
				assert_eq!(gamestate.board.pieces.to_fen(), fen);
			}
		}
	}
	gamestate
}

// returns None if the action was successfull, but yields no response
fn do_action(gamestate: &mut GameState, action: ActionInfo, i: usize) -> Option<ActionResponse> {
	match action {
		ActionInfo::Mov(mov) => {
			let mov = Move::from_str(mov)
				.unwrap_or_else(|_| panic!("{mov} should be a move at check {i}"));
			let response = gamestate.try_move(mov).unwrap_or_else(|| {
				panic!(
					"the move {mov} was illegal on the board {} at check {i}",
					gamestate.board.pieces.to_fen()
				)
			});
			Some(response)
		}
		ActionInfo::IllegalMov(mov) => {
			let mov = Move::from_str(mov)
				.unwrap_or_else(|_| panic!("{mov} should be a move at check {i}"));
			if gamestate.try_move(mov).is_some() {
				panic!(
					"the move {mov} was expected to be illegal,\
					but was legal on board {} at check {i}",
					gamestate.board.pieces.to_fen()
				)
			}
			None
		}
		ActionInfo::Reroll(index) => Some(gamestate.reroll_rule(index)),
		ActionInfo::ForceRule(index, rule) => Some(gamestate.force_rule(index, rule)),
		ActionInfo::Promote(kind) => Some(gamestate.promote(kind)),
	}
}

// ###############
// # CONVENIENCE #
// ###############

use ActionInfo::*;
use ActionResponse::{NewTurn as New, SameTurn as Same};
use Check::{Action as A, Fen as F};
use PieceKind::*;
use PlayerColor::{Black as B, White as W};
use Rule::*;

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
		(STANDARD, 4, 0, true),
		&[],
		Box::new([
			A(W, Mov("d2d4"), New),
			A(B, Mov("c7c5"), New),
			A(W, Mov("d4c5"), New),
			A(B, Mov("b8c6"), New),
			A(W, IllegalMov("c5c6"), New),
			A(W, IllegalMov("c5b6"), New),
		]),
	);
}

#[test]
fn standard_to_en_passant_and_castle() {
	action_sequence(
		(STANDARD, 4, 0, true),
		&[],
		Box::new([
			A(W, Mov("c2c4"), New), // start pawns advanture
			A(B, Mov("g7g6"), New), // move pawn out of way of bishop
			A(W, Mov("c4c5"), New), // continue pawns adventure
			A(B, Mov("f8g7"), New), // move bishop out of the way of castle
			A(W, Mov("h2h3"), New), // waiting...
			A(B, Mov("d7d5"), New), // black pawn in position
			A(W, Mov("c5d6"), New), // ### en passant move ###
			A(B, Mov("g8f6"), New), // move knight out of the way of castle
			A(W, Mov("b1a3"), New), // waiting...
			A(B, Mov("e8g8"), New), // ### castle move ###
			F("rnbq1!r!k1/ppp1pp!bp/3!P1!n!p1/8/8/!N6!P/PP1PPPP1/R1BQKBNR"),
		]),
	);
}

#[test]
fn immortal_en_passant() {
	action_sequence(
		("8/8/8/2p5/8/1P6/8/8", 4, 0, true),
		&[],
		Box::new([A(W, Mov("b3b5"), New), A(B, Mov("c5b4"), New)]),
	);
	action_sequence(
		("8/8/8/2p5/8/1P6/8/8", 4, 0, true),
		&[ImmortalPawns],
		Box::new([A(W, Mov("b3b5"), New), A(B, IllegalMov("c5b4"), New)]),
	);
}

#[test]
fn long_castle() {
	action_sequence(
		("8/8/8/K6R/8/8/8/8", 4, 0, true),
		&[],
		Box::new([A(W, Mov("a5c5"), New), F("8/8/8/1!R!K5/8/8/8/8")]),
	);
}

#[test]
fn short_castle() {
	action_sequence(
		("8/8/8/K1R5/8/8/8/8", 4, 0, true),
		&[],
		Box::new([A(W, Mov("a5c5"), New), F("8/8/8/1!R!K5/8/8/8/8")]),
	);
}

#[test]
fn very_short_castle() {
	action_sequence(
		("8/8/8/KR6/8/8/8/8", 4, 0, true),
		&[],
		Box::new([A(W, Mov("a5c5"), New), F("8/8/8/1R!K5/8/8/8/8")]),
	);
}

#[test]
fn cant_take_castle() {
	action_sequence(
		("8/8/8/8/8/8/5!k2/R3K3", 4, 0, false),
		&[],
		Box::new([
			A(W, Mov("e1c1"), New),
			A(B, Mov("f2e1"), New),
			F("8/8/8/8/8/8/8/3!R!k3"),
		]),
	);
	action_sequence(
		("8/8/8/8/8/8/5!k2/R3K3", 4, 0, false),
		&[NoTakeSameValue],
		Box::new([
			A(W, Mov("e1c1"), New),
			A(B, Mov("f2e1"), New),
			F("8/8/8/8/8/8/8/2!K!R!k3"),
		]),
	);
}

#[test]
fn knight_straight_jumping_teleport() {
	action_sequence(
		("7k/4n3/5R2/8/8/2N2P4/6K1/8", 5, 0, true),
		&[TeleportingKnight],
		Box::new([
			A(W, Mov("c3g3"), New), // knight through pawn to the right
			A(B, Mov("e7g5"), New), // knight diagonally through rook
		]),
	);
}

#[test]
fn en_passant_trail_during_castle() {
	action_sequence(
		("8/8/8/8/8/8/!p7/R3K3", 5, 0, true),
		&[EnPassantableStraights],
		Box::new([
			A(W, Mov("e1c1"), New),  // castle queen side
			A(B, Mov("a2b1"), Same), // en passant the rook
			A(B, Promote(Knight), New),
			F("8/8/8/8/8/8/8/1!n!K5"),
		]),
	);
}

#[test]
fn swap_rule_and_en_passant() {
	action_sequence(
		("r7/8/1p6/8/8/8/8/R7", 5, 0, true),
		&[TakingSwaps, EnPassantableStraights],
		Box::new([
			A(W, Mov("a1a8"), New), // white rook swaps with black rook
			F("!R7/8/1p6/8/8/8/8/!r7"),
			A(B, Mov("b6a5"), New), // black pawn en passants white rook
			F("8/8/8/!p7/8/8/8/!r7"),
		]),
	);
}

#[test]
fn cant_swap_take_if_same_value() {
	action_sequence(
		("8/8/8/4!b3/8/3N4/8/8", 5, 0, true),
		&[TakingSwaps],
		Box::new([
			A(W, Mov("d3e5"), New), // knight can swap with bishop
			F("8/8/8/4!N3/8/3!b4/8/8"),
		]),
	);
	action_sequence(
		("8/8/8/4!b3/8/3N4/8/8", 5, 0, true),
		&[TakingSwaps, NoTakeSameValue],
		Box::new([
			A(W, IllegalMov("d3e5"), New), // knight cannot swap, because they have the same value
		]),
	);
}

#[test]
fn promote_during_opponents_turn() {
	action_sequence(
		("8/1p6/8/8/8/8/8/1R6", 1, 0, true),
		&[TakingSwaps],
		Box::new([
			A(W, Mov("b1b7"), Same),    // rook swaps with pawn
			A(B, Promote(Queen), Same), // still white's turn, but black gets to promote
			A(W, ForceRule(0, NoTakeSameValue), New),
			F("8/1!R6/8/8/8/8/8/1!q6"),
			A(B, Mov("b1b7"), Same), // now it's actually black's turn
			F("8/1!q6/8/8/8/8/8/8"),
		]),
	);
}

#[test]
fn intimidated_castle() {
	action_sequence(
		("p7/8/8/8/4P3/8/PPPP1PPP/R3K3", 5, 0, true),
		&[NoMoveWithPieceInFront],
		Box::new([
			A(W, IllegalMov("e1c1"), New), // pawn is in front of rook, which would castle with king
			A(W, Mov("a2a3"), New),
			A(B, Mov("a8a7"), New),
			A(W, Mov("e1c1"), New), // now that the a2 pawn is gone, you can castle
			F("8/!p7/8/8/4P3/!P7/1PPP1PPP/2!K!R4"),
		]),
	);
	action_sequence(
		("p7/8/8/8/4P3/8/PPPP1PPP/3RK3", 5, 0, true),
		&[NoMoveWithPieceInFront],
		Box::new([
			A(W, Mov("e1c1"), New), // the rook doesnt have to move for this castle, so it works
			F("p7/8/8/8/4P3/8/PPPP1PPP/2!KR4"), // notice that the rook has not moved
		]),
	);
}

#[test]
fn double_mirrored() {
	action_sequence(
		("r6r/8/8/8/8/8/1B6/r6r", 5, 0, true),
		&[RankMirroredTakes, FileMirroredTakes],
		Box::new([
			A(W, Mov("b2a1"), New),
			// the rook in the top right does not get killed,
			// because the mirrored takes don't also get mirrored
			F("7r/8/8/8/8/8/8/!B7"),
		]),
	);
}

#[test]
fn mirrored_pawn_take() {
	action_sequence(
		("7p/Q7/Q7/8/8/8/8/1P6", 5, 0, true),
		&[RankMirroredTakes, TakingOwnPieces],
		Box::new([
			A(W, Mov("b1a2"), New), // pawn takes queen mirrored without anything being at a2
			F("7p/8/Q7/8/8/8/!P7/8"),
			A(B, Mov("h8h7"), New),
			A(W, Mov("a2a3"), New), // a walk should not take anything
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
		("8/q7/8/8/8/8/8/1P6", 5, 0, true),
		&[RankMirroredTakes, LethalTakeHigherValue],
		Box::new([
			A(W, Mov("b1a2"), New), // should the pawn die due to this take?
			F("8/8/8/8/8/8/8/8"),
		]),
	);
}

#[test]
fn deterministic_multi_promotion() {
	// promotion order is: left to right, bottom to top
	action_sequence(
		("P6P/4P3/8/8/8/8/8/pppppppp", 5, 0, false),
		&[],
		Box::new([
			A(W, Mov("e7e8"), Same),
			A(B, Promote(Rook), Same),   // pawn on a1
			A(B, Promote(Knight), Same), // pawn on b1
			A(B, Promote(Bishop), Same), // pawn on c1
			A(B, Promote(Queen), Same),  // pawn on d1
			F("P3!P2P/8/8/8/8/8/8/rnbqpppp"),
			A(B, Promote(Rook), Same),   // pawn on e1
			A(B, Promote(Knight), Same), // pawn on f1
			A(B, Promote(Bishop), Same), // pawn on g1
			A(B, Promote(Queen), Same),  // pawn on h1
			F("P3!P2P/8/8/8/8/8/8/rnbqrnbq"),
			A(W, Promote(Queen), Same),  // pawn on a8
			A(W, Promote(Bishop), Same), // pawn on e8
			A(W, Promote(Knight), New),  // pawn on h8
			F("Q3!B2N/8/8/8/8/8/8/rnbqrnbq"),
		]),
	);
}

#[test]
fn promote_immediately_after_reroll() {
	action_sequence(
		("8/8/8/8/r7/7!p/P7/8", 1, 0, false),
		&[ImmortalPawns],
		Box::new([
			A(W, Mov("a2a3"), Same),                // the black pawn cannot promote yet
			A(W, ForceRule(0, EarlyPromote), Same), // allows the black pawn to promote
			A(B, Promote(Knight), New),             // promotes immediately after
			F("8/8/8/8/r7/!P6!n/8/8"),
		]),
	);
}

#[test]
fn pawns_cannot_take_empty_during_swap_rule() {
	action_sequence(
		("8/8/8/8/8/8/P7/8", 5, 0, false),
		&[TakingSwaps],
		Box::new([
			A(W, IllegalMov("a2b3"), New), // pawn cannot take, because nothing is there
			A(W, Mov("a2a3"), New),        // pawn can still move normally though
		]),
	);
}

// ##############
// # LONG TESTS #
// ##############

#[test]
fn long_game0() {
	action_sequence(
		(STANDARD, 4, 0, true),
		&[SwapRBMoves, NoTakeSameValue, KingCantTake],
		Box::new([
			A(W, Mov("e2e4"), New),
			A(B, Mov("e7e5"), New),
			A(W, Mov("g1f3"), New),
			A(B, Mov("d7d6"), Same),
			A(B, ForceRule(0, BackwardsPawns), New),
			A(W, Mov("f1c4"), New),
			A(B, Mov("b8c6"), New),
			A(W, Mov("c2c3"), Same),
			A(W, ForceRule(2, KingCastleWithAnything), New),
			A(B, Mov("f7f5"), New),
			A(W, Mov("d2d3"), New),
			A(B, Mov("g8f6"), New),
			A(W, Mov("e4e3"), New),
			A(B, Mov("d6d5"), Same),
			A(B, ForceRule(1, ImmortalPawns), New),
			A(W, Mov("c4b3"), New),
			A(B, Mov("e5e4"), New),
			A(W, Mov("f3d4"), Same),
			A(W, ForceRule(0, EarlyPromote), New),
			A(B, Mov("c6d4"), New),
			A(W, Mov("c3d4"), New),
			A(B, Mov("f5f4"), New),
			A(W, Mov("b1c3"), New),
			A(B, Mov("c7c5"), Same),
			A(B, ForceRule(0, KingCantTake), New),
			A(W, Mov("f2f3"), New),
			A(B, Mov("c5c4"), New),
			A(W, Mov("b3a4"), Same),
			A(W, ForceRule(1, EnPassantableStraights), New),
			A(B, Mov("c8d7"), New),
			A(W, Mov("d3e4"), New),
			A(B, Mov("d5e4"), New),
			A(W, Mov("f3e4"), New),
			A(B, Mov("d8a5"), Same),
			A(B, ForceRule(2, ImmortalPawns), New),
			A(W, Mov("b2b4"), New),
			A(B, Mov("a5b6"), New),
			A(W, Mov("e4e5"), Same),
			A(W, ForceRule(1, SwapRBMoves), New),
			A(B, Mov("f6g4"), New),
			A(W, Mov("d1g4"), New),
			A(B, Mov("f4f3"), New),
			A(W, Mov("g4d7"), New),
			A(B, IllegalMov("e8d7"), New),
			F("r3kb1r/pp1!Q2pp/1!q6/4!P3/!B!P!p!P4/2!N1!P!p2/P5PP/R1B1K2R"),
		]),
	);
}

#[test]
fn random_game0() {
	action_sequence(
		(STANDARD, 4, 0, true),
		&[
			EnPassantableStraights,
			BackwardsPawns,
			KingCastleWithAnything,
		],
		Box::new([
			A(W, Mov("e2e4"), New),
			A(B, Mov("f7f6"), New),
			F("rnbqkbnr/ppppp1pp/5!p2/8/4!P3/8/PPPP1PPP/RNBQKBNR"),
			A(W, IllegalMov("g1f2"), New),
			A(W, Mov("f1c4"), New),
			A(B, Mov("f6f7"), Same),
			A(B, ForceRule(2, SwapRBMoves), New),
			A(W, IllegalMov("c4e4"), New),
			F("rnbqkbnr/ppppp!ppp/8/8/2!B1!P3/8/PPPP1PPP/RNBQK1NR"),
			A(W, Mov("c4d4"), New),
			A(B, Mov("g7g6"), New),
			A(W, Mov("g1f3"), Same),
			A(W, ForceRule(1, NoMoveBack), New),
			A(B, Mov("h8d4"), New),
			F("rnbqkbn1/ppppp!p1p/6!p1/8/3!r!P3/5!N2/PPPP1PPP/RNBQK2R"),
		]),
	);
}

#[test]
fn long_game1() {
	action_sequence(
		(STANDARD, 5, 0x57e8430b76022a01, true),
		&[
			LethalTakeHigherValue,
			NoTakeSameValue,
			NoMoveWithPieceInFront,
		],
		Box::new([
			A(W, Mov("e2e4"), New),
			A(B, Mov("e7e5"), New),
			A(W, Mov("d2d4"), New),
			A(B, Mov("d7d5"), Same),
			A(B, ForceRule(2, EarlyPromote), New),
			A(W, IllegalMov("d4e5"), New),
			A(W, IllegalMov("e4d5"), New),
			A(W, Mov("b1c3"), New),
			A(B, Mov("g8f6"), New),
			A(W, Mov("f2f3"), New),
			A(B, Mov("c7c6"), New),
			A(W, Mov("g2g4"), Same),
			A(W, ForceRule(1, KingCantTake), New),
			A(B, Mov("e5d4"), New),
			A(W, Mov("d1d4"), New),
			A(B, Mov("g7g5"), New),
			A(W, Mov("c1g5"), New),
			A(B, Mov("c6c5"), Same),
			A(B, ForceRule(1, NoTakeSameValue), New),
			A(W, Mov("d4f6"), New),
			A(B, IllegalMov("d8f6"), New),
			A(B, Mov("h8g8"), New),
			A(W, IllegalMov("f6f6"), New),
			A(W, Mov("f6e5"), New),
			A(B, Mov("c8e6"), New),
			A(W, Mov("g5d8"), Same),
			A(W, ForceRule(1, EnPassantableStraights), New),
			A(B, Mov("b8c6"), New),
			A(W, Mov("f1b5"), New),
			A(B, Mov("d5c4"), New),
			A(W, Mov("e5c7"), New),
			A(B, Mov("a8d8"), Same),
			A(B, ForceRule(0, NoMoveBack), New),
			A(W, IllegalMov("c7f4"), New),
			A(W, Mov("a1d1"), New),
			A(B, Mov("f8d6"), New),
			A(W, Mov("c3b5"), New),
			A(B, Mov("d8d7"), New),
			A(W, IllegalMov("f7f7"), New),
			A(W, Mov("b5d6"), Same),
			A(W, ForceRule(2, SwapRBMoves), New),
			A(B, Mov("e6d6"), New),
			A(W, IllegalMov("d1d6"), New),
			A(W, Mov("c7b8"), New),
			A(B, IllegalMov("c6b8"), New),
			A(B, IllegalMov("d6b8"), New),
			A(B, IllegalMov("d6h2"), New),
			A(B, IllegalMov("d7d8"), New),
			A(B, Mov("e8e7"), New),
			A(W, Mov("b8g8"), New),
			A(B, Mov("d6d1"), Same),
			A(B, ForceRule(1, KingCastleWithAnything), New),
			A(W, Mov("e1d1"), New),
			A(B, Mov("f7f6"), New),
			A(W, Mov("g1e2"), New),
			A(B, Mov("d7e6"), New),
			A(W, IllegalMov("d1b1"), New),
			A(W, Mov("d1f1"), Same),
			A(W, ForceRule(2, EarlyPromote), New),
			A(B, Mov("b7b5"), New),
			A(W, Mov("e2c3"), New),
			A(B, Mov("a7a6"), New),
			A(W, IllegalMov("f1h1"), New),
			A(W, Mov("e1d1"), New),
			A(B, Mov("c6e5"), Same),
			A(B, ForceRule(2, NoTakeSameValue), New),
			A(W, Mov("f1e2"), New),
			A(B, Mov("f6f5"), New),
			A(W, Mov("c3d5"), New),
			A(B, Mov("e7d6"), New),
			A(W, Mov("g8d8"), Same),
			A(W, ForceRule(0, BishopOneCardinal), New),
			A(B, Mov("d6c6"), New),
			A(W, Mov("d8c7"), New),
			A(B, Mov("c6e6"), New),
			A(W, Mov("c7c6"), New),
			F("8/7p/!p1!Q!r4/1!p!p!N!n!p2/4!P1!P1/5!P2/PPP1!K2P/3!R4"),
		]),
	);
}

#[test]
fn long_game2() {
	action_sequence(
		(STANDARD, 5, 0x95bcf3fbb50ccdaa, true),
		&[BishopOneCardinal, KingCantTake, LethalTakeHigherValue],
		Box::new([
			A(W, Mov("e2e4"), New),
			A(B, Mov("b7b6"), New),
			A(W, Mov("f1c4"), New),
			A(B, Mov("c8b7"), Same),
			A(B, ForceRule(1, TeleportingKnight), New),
			A(W, Mov("d1g4"), New),
			A(B, IllegalMov("b8g4"), New),
			A(B, Mov("e7e6"), New),
			A(W, Mov("d2d3"), New),
			A(B, Mov("b8f6"), New),
			A(W, Mov("b2b3"), Same),
			A(W, ForceRule(2, EarlyPromote), New),
			A(B, Mov("h7h5"), New),
			A(W, Mov("g4f4"), New),
			A(B, IllegalMov("f6e4"), New),
			A(B, Mov("g7g5"), New),
			A(W, Mov("f4e3"), New),
			A(B, Mov("f6g4"), Same),
			A(B, ForceRule(1, NoTakeSameValue), New),
			A(W, Mov("e3g5"), New),
			A(B, Mov("f8c5"), New),
			A(W, IllegalMov("c4c5"), New),
			A(W, Mov("h2h3"), New),
			A(B, IllegalMov("c5f3"), New),
			A(B, IllegalMov("g4f3"), New),
			A(B, Mov("g4f2"), New),
			A(W, Mov("h1h2"), Same),
			A(W, ForceRule(2, KingCantTake), New),
			A(B, Mov("d8f6"), New),
			A(W, Mov("c2c3"), New),
			A(B, Mov("f2e4"), New),
			A(W, Mov("d3e4"), New),
			A(B, IllegalMov("g5f4"), New),
			A(B, Mov("f6f2"), Same),
			A(B, ForceRule(0, EnPassantableStraights), New),
			A(W, IllegalMov("g2f3"), New),
			A(W, IllegalMov("e1f2"), New),
			A(W, Mov("e1d1"), New),
			A(B, Mov("f2g1"), New),
			F("r3k1nr/p!bpp1p2/1!p2!p3/2!b3!Q!p/2!B1!P3/1!P!P4!P/P5P!R/RNB!K2!q1"),
			A(W, Mov("d1c2"), New),
			A(B, Mov("g1c1"), New),
			A(W, IllegalMov("g5c1"), New),
			A(W, IllegalMov("c2c1"), New),
			A(W, Mov("c2d3"), Same),
			A(W, ForceRule(2, BackwardsPawns), New),
			A(B, Mov("c1d1"), New),
			A(W, Mov("b1d2"), New),
			A(B, Mov("b7e4"), New),
			A(W, Mov("d3e4"), New),
			A(B, Mov("d1a1"), Same),
			A(B, ForceRule(2, BishopOneCardinal), New),
			A(W, Mov("g2g4"), New),
			A(B, Mov("a1g1"), New),
			A(W, Mov("d2f3"), New),
			A(B, Mov("g1e3"), New),
			A(W, Mov("e4e3"), Same),
			A(W, ForceRule(0, SwapRBMoves), New),
			A(B, Mov("c5g5"), New),
			A(W, Mov("h2c7"), New),
			A(B, IllegalMov("h5g4"), New),
			A(B, Mov("d7d5"), New),
			A(W, Mov("c4a4"), New),
			A(B, Mov("h8c3"), Same),
			A(B, ForceRule(2, BackwardsPawns), New),
			A(W, Mov("c7d6"), New),
			A(B, Mov("a8c6"), New),
			A(W, Mov("a4a7"), New),
			A(B, Mov("b6a7"), New),
			A(W, Mov("e3d3"), Same),
			A(W, ForceRule(1, KingCantTake), New),
			A(B, Mov("c6b5"), New),
			A(W, Mov("d3e3"), New),
			F("4k1n1/!p4p2/3!R!p3/1!r1!p2!b!p/6!P1/1!P!r1!K!N1!P/P7/8"),
			A(B, Mov("g5g4"), New),
			A(W, Mov("h3g4"), New),
			A(B, Mov("h5g4"), Same),
			A(B, ForceRule(0, TeleportingKnight), New),
			A(W, Mov("e3f2"), New),
			A(B, Mov("c3f3"), New),
			A(W, Mov("f2e2"), New),
			A(B, Mov("g4g3"), New),
			A(W, Mov("d6d8"), Same),
			A(W, ForceRule(2, EnPassantableStraights), New),
			A(B, Mov("e8e7"), New),
			A(W, Mov("d8g8"), New),
			A(B, Mov("f3f2"), New),
			A(W, Mov("e2d3"), New),
			A(B, Mov("g3g2"), Same),
			A(B, ForceRule(0, SwapRBMoves), New),
			A(W, Mov("d3c3"), New),
			A(B, Mov("g2g1"), Same),
			A(B, Promote(Queen), New),
			A(W, Mov("c3b4"), New),
			A(B, Mov("g1g8"), New),
			A(W, Mov("a2a4"), Same),
			A(W, ForceRule(1, LethalTakeHigherValue), New),
			A(B, Mov("f2e1"), New),
			A(W, Mov("b4b5"), New),
			A(B, Mov("g8e8"), New),
			A(W, Mov("b5c5"), New),
			A(B, Mov("f7f5"), Same),
			A(B, ForceRule(0, KingCantTake), New),
			A(W, Mov("a4a5"), New),
			A(B, Mov("e1e4"), New),
			A(W, Mov("a5a6"), New),
			A(B, Mov("e8c6"), New),
			A(W, IllegalMov("c5c6"), New),
			A(W, Mov("c5d4"), Same),
			A(W, ForceRule(0, EarlyPromote), Same),
			// In the original game, black would have moved here first, and then
			// white would promote, but this was due to rule rerolls incorrectly not
			// checking whether a piece can promote and has since been fixed.
			// This test has swapped the order of these 2 actions to reflect this fix.
			A(W, Promote(Queen), New), // white promotes here during black's turn
			A(B, Mov("e4d4"), New),
			F("8/!p3!k3/!Q1!q1!p3/3!p1!p2/8/1!P6/8/8"),
		]),
	);
}

#[test]
fn long_game3() {
	action_sequence(
		(STANDARD, 5, 0x52cac746643f66df, true),
		&[BackwardsPawns, NoTakeSameValue, KingCantTake],
		Box::new([
			A(W, Mov("e2e4"), New),
			A(B, Mov("e7e5"), New),
			A(W, Mov("g1f3"), New),
			A(B, Mov("d7d6"), Same),
			A(B, ForceRule(2, TeleportingKnight), New),
			A(W, Mov("d2d4"), New),
			A(B, IllegalMov("e5d4"), New),
			A(B, Mov("b8b5"), New),
			A(W, Mov("c2c4"), New),
			A(B, Mov("b5f4"), New),
			A(W, IllegalMov("b1e8"), New),
			A(W, Mov("b1g4"), Same),
			A(W, ForceRule(2, RankMirroredTakes), New),
			A(B, Mov("g8f6"), New),
			A(W, Mov("c1e3"), New),
			A(B, Mov("c8e6"), New),
			A(W, Mov("d1a4"), New),
			A(B, Mov("c7c6"), Same),
			A(B, ForceRule(0, EarlyPromote), New),
			A(W, Mov("a1d1"), New),
			A(B, Mov("f4g2"), New),
			A(W, IllegalMov("f1g2"), New),
			A(W, IllegalMov("f1g2"), New),
			A(W, IllegalMov("f1g2"), New),
			A(W, IllegalMov("f1g2"), New),
			A(W, Mov("e1d2"), New),
			A(B, Mov("e6d7"), New),
			F("r3kb1r/pp1!b1ppp/2!p!p1!n2/4!p3/!Q1!P!P!P1!N1/4!B!N2/PP3P!nP/3!R1B1R"),
		]),
	);
}

#[test]
fn long_game4() {
	action_sequence(
		(STANDARD, 5, 0xa435778b7b79e4a2, true),
		&[LethalTakeHigherValue, KingCastleWithAnything, ImmortalPawns],
		Box::new([
			A(W, Mov("e2e4"), New),
			A(B, Mov("d7d5"), New),
			A(W, IllegalMov("e4d5"), New),
			A(W, Mov("d2d4"), New),
			A(B, Mov("c7c5"), Same),
			A(B, ForceRule(2, BackwardsPawns), New),
			A(W, Mov("d4c5"), New),
			A(B, Mov("d5e4"), New),
			A(W, Mov("f1b5"), New),
			A(B, Mov("b8c6"), New),
			A(W, Mov("d1d8"), Same),
			A(W, ForceRule(2, EnPassantableStraights), New),
			A(B, Mov("e8d8"), New),
			A(W, Mov("b1c3"), New),
			A(B, Mov("d8f8"), New),
			A(W, Mov("e1g1"), New),
			A(B, Mov("c6d4"), Same),
			A(B, ForceRule(0, NoTakeSameValue), New),
			A(W, Mov("b5e2"), New),
			A(B, IllegalMov("c8e5"), New),
			A(B, Mov("c8f5"), New),
			A(W, Mov("c3e4"), New),
			A(B, Mov("d4c2"), New),
			A(W, Mov("a1b1"), Same),
			A(W, ForceRule(2, KingCantTake), New),
			A(B, Mov("e8b5"), New),
			A(W, Mov("b2b4"), New),
			A(B, Mov("a8d8"), New),
			A(W, Mov("f1e3"), New),
			A(B, Mov("g8f6"), Same),
			A(B, ForceRule(1, BackwardsPawns), New),
			A(W, Mov("b4b3"), New),
			A(B, Mov("c2a3"), New),
			A(W, Mov("b1b2"), New),
			A(B, Mov("b5d3"), New),
			A(W, Mov("c5c4"), Same),
			A(W, ForceRule(2, NoMoveWithPieceInFront), New),
			A(B, Mov("d3b1"), New),
			A(W, IllegalMov("a2b1"), New),
			A(W, IllegalMov("b2b1"), New),
			F("3!r1!k1r/pp2pppp/5!n2/5!b2/2!P1!N3/!n!P2!N3/P!R2!BPPP/1!bB3!KR"),
			A(W, Mov("e4g5"), New),
			A(B, Mov("g7g6"), New),
			A(W, IllegalMov("g5h7"), New),
			A(W, Mov("b3b4"), New),
			A(B, IllegalMov("a3c4"), New),
			A(B, IllegalMov("f6h7"), New),
			A(B, Mov("b1e4"), Same),
			A(B, ForceRule(1, SwapRBMoves), New),
			A(W, Mov("f2f4"), New),
			A(B, Mov("h7h6"), New),
			A(W, Mov("h2h4"), New),
			A(B, Mov("d8b6"), New),
			A(W, Mov("b2a3"), Same),
			A(W, ForceRule(1, MovingTogglesVisibility), New),
			A(B, Mov("b6b4"), New),
			A(W, Mov("a3a7"), New),
			A(B, Mov("b4c4"), New),
			A(W, Mov("a7a8"), New),
			A(B, IllegalMov("f8g7"), New),
			A(B, Mov("c4c8"), Same),
			A(B, ForceRule(2, KingCastleWithAnything), New),
			A(W, IllegalMov("a8f8"), New),
			A(W, Mov("c1a3"), New),
			A(B, Mov("b7b5"), New),
			A(W, Mov("g5f3"), New),
			A(B, Mov("e4a8"), New),
			A(W, Mov("e2b5"), Same),
			A(W, ForceRule(1, NoMoveBack), New),
			A(B, Mov("c8c1"), New),
			A(W, Mov("g1f2"), New),
			A(B, Mov("f6e4"), New),
			A(W, Mov("f2e2"), New),
			A(B, Mov("e4g3"), Same),
			A(B, ForceRule(2, KingCantTake), New),
			A(W, Mov("e2d2"), New),
			A(B, Mov("g3h1"), New),
			A(W, Mov("f3e5"), New),
			A(B, Mov("f8g7"), New),
			A(W, Mov("g2g4"), Same),
			A(W, ForceRule(0, LethalTakeHigherValue), New),
			A(B, Mov("h8d8"), New),
			A(W, Mov("d2c3"), New),
			A(B, Mov("f7f6"), New),
			A(W, Mov("g4f5"), New),
			A(B, Mov("f6e5"), Same),
			A(B, ForceRule(1, BishopOneCardinal), New),
			A(W, Mov("a3c1"), New),
			A(B, Mov("d8d3"), New),
			A(W, Mov("b5d3"), New),
			A(B, Mov("e7e5"), New),
			A(W, Mov("f4e5"), Same),
			A(W, ForceRule(1, RankMirroredTakes), New),
			A(B, Mov("g7h7"), New),
			A(W, Mov("e5e6"), New),
			A(B, Mov("h1f2"), New),
			A(W, Mov("e6f7"), New),
			F("?!b7/7!k/6!p!p/8/7!P/2!K1!N3/P7/8"),
			A(B, Mov("g6g5"), Same),
			A(B, ForceRule(2, LethalTakeLowerValue), New),
			A(W, Mov("c3d3"), New),
			A(B, Mov("g5h4"), New),
			A(W, Mov("e3f1"), New),
			A(B, Mov("h7g7"), New),
			A(W, Mov("a2a4"), Same),
			A(W, ForceRule(0, MovingTogglesVisibility), New),
			A(B, Mov("g7f6"), New),
			A(W, Mov("f1d2"), New),
			A(B, Mov("f6g5"), New),
			A(W, Mov("a4a5"), New),
			A(B, Mov("g5g4"), Same),
			A(B, ForceRule(0, TakingSwaps), New),
			A(W, Mov("d2b3"), New),
			F("?!b7/8/7!p/?!P7/6?!k!p/1?!N1!K4/8/8"),
			A(B, Mov("h4h3"), New),
			A(W, Mov("a5a6"), New),
			A(B, Mov("h3h2"), New),
			A(W, Mov("b3a1"), Same),
			A(W, ForceRule(1, FileMirroredTakes), New),
			F("8/8/?!P6!p/8/6?!k1/3!K4/7!p/?!N7"),
			A(B, Mov("h2h1"), Same),
			// in the original game, the knight at a1 got killed here,
			// but this has since been fixed, and these FENs were adjusted
			F("8/8/?!P6!p/8/6?!k1/3!K4/8/?!N6!p"),
			A(B, Promote(Queen), New),
			A(W, Mov("a6a7"), New),
			A(B, Mov("h6h5"), New),
			A(W, Mov("a7a8"), Same),
			A(W, Promote(Queen), New),
			A(B, Mov("h1a8"), Same),
			A(B, ForceRule(1, RankMirroredTakes), New),
			A(W, Mov("h1g1"), New),
			A(B, Mov("a8g8"), New),
			A(W, Mov("d3e4"), New),
			A(B, Mov("g8d8"), New),
			A(W, Mov("e4e5"), Same),
			A(W, ForceRule(2, NoMoveBack), New),
			A(B, Mov("d8d6"), New),
			A(W, Mov("e5d6"), New),
			A(B, Mov("e5d4"), New),
			A(W, Mov("d6e7"), New),
			A(B, Mov("d4e4"), Same),
			A(B, ForceRule(0, EnPassantableStraights), New),
			A(W, Mov("e7f7"), New),
			A(B, Mov("e4c2"), New),
			A(W, Mov("f7f8"), New),
			A(B, Mov("c2c1"), New),
			A(W, Mov("f8g8"), Same),
			A(W, ForceRule(1, NoMoveWithPieceInFront), New),
			A(B, Mov("h5h4"), New),
			A(W, Mov("g8f8"), New),
			A(B, Mov("h4h3"), New),
			A(W, Mov("f8g8"), New),
			A(B, Mov("h3h2"), Same),
			A(B, ForceRule(2, NoTakeSameValue), New),
			A(W, Mov("g8g7"), New),
			A(B, Mov("h2h1"), Same),
			A(B, Promote(Queen), New),
			A(W, Mov("g7f6"), New),
			A(B, Mov("h1f3"), New),
			A(W, Mov("f6g5"), Same),
			A(W, ForceRule(2, MovingTogglesVisibility), New),
			A(B, Mov("g4g5"), New),
			F("8/8/8/6!k1/8/5!q2/8/?!N1!q5"),
		]),
	);
}
