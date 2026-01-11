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

// #####################
// # MACRO DEFINITIONS #
// #####################

macro_rules! action_sequence {
	[$start_fen:tt $max_reroll:literal [$($rule:ident),* $(,)?] $seed:literal $((legality $check_legal:literal))?; $(
		$player_color:ident [$($action:tt)*] $expected_response:tt;
		$(-> $fen_check:literal;)?
	)*] => {{
		let mut gamestate = new_gamestate!($start_fen $max_reroll [$($rule,)*] $seed);
		$( gamestate.check_legality = $check_legal; )?
		$(
			loop {
				assert_eq!(gamestate.get_actionable_player(), player_color!($player_color));
				let _response = action!(gamestate, $($action)*);
				assert!(matches!(_response, response!($expected_response)));
				break;
			}
			$( assert_eq!(gamestate.board.pieces.to_fen(), $fen_check); )?
		)*
		gamestate
	}};
}

macro_rules! action {
	($gamestate:expr, move $mov:literal) => {{
		let mov = Move::from_str($mov).expect(concat!($mov, " should be a move"));
		match $gamestate.try_move(mov) {
			Some(x) => x,
			None => panic!(
				"the move {mov} was illegal on the board {}",
				$gamestate.board.pieces.to_fen()
			),
		}
	}};
	($gamestate:expr, illegal move $mov:literal) => {{
		let mov = Move::from_str($mov).expect(concat!($mov, " should be a move"));
		match $gamestate.try_move(mov) {
			Some(_) => panic!(
				"the move {mov} was expected to be illegal, but was legal (on board: {})",
				$gamestate.board.pieces.to_fen()
			),
			None => break,
		}
	}};
	($gamestate:expr, promote $kind:ident) => {
		$gamestate.promote(PieceKind::$kind)
	};
	($gamestate:expr, reroll $index:literal) => {
		$gamestate.reroll_rule($index)
	};
	($gamestate:expr, force rule $index:literal $rule:ident) => {
		$gamestate.force_rule($index, Rule::$rule)
	};
}

macro_rules! new_gamestate {
	(standard $max_reroll:literal [$($rule:ident,)*] $seed:literal) => {
		GameState::new(
			Board::new_standard(),
			$max_reroll,
			RuleSet::from_vec(vec![$(Rule::$rule,)*]),
			ChaCha12Rng::seed_from_u64($seed),
		)
	};
	($fen:literal $max_reroll:literal [$($rule:ident,)*] $seed:literal) => {
		GameState::new(
			Board::from_pieces(Pieces::from_fen($fen).unwrap()),
			$max_reroll,
			RuleSet::from_vec(vec![$(Rule::$rule,)*]),
			ChaCha12Rng::seed_from_u64($seed),
		)
	};
}

#[rustfmt::skip]
macro_rules! response {
	(same) => { ActionResponse::SameTurn };
	(new) => { ActionResponse::NewTurn };
	(end) => { ActionResponse::GameEnd { .. } };
}

#[rustfmt::skip]
macro_rules! player_color {
	(w) => { PlayerColor::White };
	(b) => { PlayerColor::Black };
}

// ################
// # SIMPLE TESTS #
// ################

#[test]
fn standard_pieces_fen() {
	let board = Board::new_standard();
	let fen = board.pieces.to_fen();
	let expected = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
	assert_eq!(fen, expected);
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
#[allow(unreachable_code)]
fn basic_pawn_moves() {
	action_sequence![
		standard 4 [] 0;
		w [move "d2d4"] new;
		b [move "c7c5"] new;
		w [move "d4c5"] new;
		b [move "b8c6"] new;
		w [illegal move "c5c6"] new;
		w [illegal move "c5b6"] new;
	];
}

#[test]
fn standard_to_en_passant_and_castle() {
	action_sequence![
		standard 4 [] 0;
		w [move "c2c4"] new; // start pawns advanture
		b [move "g7g6"] new; // move pawn out of way of bishop
		w [move "c4c5"] new; // continue pawns adventure
		b [move "f8g7"] new; // move bishop out of the way of castle
		w [move "h2h3"] new; // waiting...
		b [move "d7d5"] new; // black pawn in position
		w [move "c5d6"] new; // ### en passant move ###
		b [move "g8f6"] new; // move knight out of the way of castle
		w [move "b1a3"] new; // waiting...
		b [move "e8g8"] new; // ### castle move ###
		-> "rnbq1!r!k1/ppp1pp!bp/3!P1!n!p1/8/8/!N6!P/PP1PPPP1/R1BQKBNR";
	];
}

#[test]
#[allow(unreachable_code)]
fn immortal_en_passant() {
	action_sequence![
		"8/8/8/2p5/8/1P6/8/8" 4 [] 0;
		w [move "b3b5"] new;
		b [move "c5b4"] new;
	];
	action_sequence![
		"8/8/8/2p5/8/1P6/8/8" 4 [ImmortalPawns] 0;
		w [move "b3b5"] new;
		b [illegal move "c5b4"] new;
	];
}

#[test]
fn long_castle() {
	action_sequence![
		"8/8/8/K6R/8/8/8/8" 4 [] 0;
		w [move "a5c5"] new;
		-> "8/8/8/1!R!K5/8/8/8/8";
	];
}

#[test]
fn short_castle() {
	action_sequence![
		"8/8/8/K1R5/8/8/8/8" 4 [] 0;
		w [move "a5c5"] new;
		-> "8/8/8/1!R!K5/8/8/8/8";
	];
}

#[test]
fn very_short_castle() {
	action_sequence![
		"8/8/8/KR6/8/8/8/8" 4 [] 0;
		w [move "a5c5"] new;
		-> "8/8/8/1R!K5/8/8/8/8";
	];
}

#[test]
fn cant_take_castle() {
	action_sequence![
		"8/8/8/8/8/8/5!k2/R3K3" 4 [] 0 (legality false);
		w [move "e1c1"] new;
		b [move "f2e1"] new;
		-> "8/8/8/8/8/8/8/3!R!k3";
	];
	action_sequence![
		"8/8/8/8/8/8/5!k2/R3K3" 4 [NoTakeSameValue] 0 (legality false);
		w [move "e1c1"] new;
		b [move "f2e1"] new;
		-> "8/8/8/8/8/8/8/2!K!R!k3";
	];
}

#[test]
fn knight_straight_jumping_teleport() {
	action_sequence![
		"7k/4n3/5R2/8/8/2N2P4/6K1/8" 5 [TeleportingKnight] 0;
		w [move "c3g3"] new; // knight through pawn to the right
		b [move "e7g5"] new; // knight diagonally through rook
	];
}

#[test]
fn en_passant_trail_during_castle() {
	action_sequence![
		"8/8/8/8/8/8/!p7/R3K3" 5 [EnPassantableStraights] 0;
		w [move "e1c1"] new; // castle queen side
		b [move "a2b1"] same; // en passant the rook
		b [promote Knight] new;
		-> "8/8/8/8/8/8/8/1!n!K5";
	];
}

#[test]
fn swap_rule_and_en_passant() {
	action_sequence![
		"r7/8/1p6/8/8/8/8/R7" 5 [TakingSwaps, EnPassantableStraights] 0;
		w [move "a1a8"] new; // white rook swaps with black rook
		-> "!R7/8/1p6/8/8/8/8/!r7";
		b [move "b6a5"] new; // black pawn en passants white rook
		-> "8/8/8/!p7/8/8/8/!r7";
	];
}

#[test]
#[allow(unreachable_code)]
fn cant_swap_take_if_same_value() {
	action_sequence![
		"8/8/8/4!b3/8/3N4/8/8" 5 [TakingSwaps] 0;
		w [move "d3e5"] new; // knight can swap with bishop
		-> "8/8/8/4!N3/8/3!b4/8/8";
	];
	action_sequence![
		"8/8/8/4!b3/8/3N4/8/8" 5 [TakingSwaps, NoTakeSameValue] 0;
		w [illegal move "d3e5"] new; // knight cannot swap, because they have the same value
	];
}

#[test]
fn promote_during_opponents_turn() {
	action_sequence![
		"8/1p6/8/8/8/8/8/1R6" 1 [TakingSwaps] 0;
		w [move "b1b7"] same; // rook swaps with pawn
		b [promote Queen] same; // still white's turn, but black gets to promote
		w [force rule 0 NoTakeSameValue] new;
		-> "8/1!R6/8/8/8/8/8/1!q6";
		b [move "b1b7"] same; // now it's actually black's turn
		-> "8/1!q6/8/8/8/8/8/8";
	];
}

#[test]
#[allow(unreachable_code)]
fn intimidated_castle() {
	action_sequence![
		"p7/8/8/8/4P3/8/PPPP1PPP/R3K3" 5 [NoMoveWithPieceInFront] 0;
		w [illegal move "e1c1"] new; // pawn is in front of rook, which would castle with king
		w [move "a2a3"] new;
		b [move "a8a7"] new;
		w [move "e1c1"] new; // now that the a2 pawn is gone, you can castle
		-> "8/!p7/8/8/4P3/!P7/1PPP1PPP/2!K!R4";
	];
	action_sequence![
		"p7/8/8/8/4P3/8/PPPP1PPP/3RK3" 5 [NoMoveWithPieceInFront] 0;
		w [move "e1c1"] new; // the rook doesnt have to move for this castle, so it works
		-> "p7/8/8/8/4P3/8/PPPP1PPP/2!KR4"; // notice that the rook has not moved
	];
}

#[test]
fn double_mirrored() {
	action_sequence![
		"r6r/8/8/8/8/8/1B6/r6r" 5 [RankMirroredTakes, FileMirroredTakes] 0;
		w [move "b2a1"] new;
		// the rook in the top right does not get killed,
		// because the mirrored takes don't also get mirrored
		-> "7r/8/8/8/8/8/8/!B7";
	];
}

#[test]
fn mirrored_pawn_take() {
	action_sequence![
		"7p/Q7/Q7/8/8/8/8/1P6" 5 [RankMirroredTakes, TakingOwnPieces] 0;
		w [move "b1a2"] new; // pawn takes queen mirrored without anything being at a2
		-> "7p/8/Q7/8/8/8/!P7/8";
		b [move "h8h7"] new;
		w [move "a2a3"] new; // a walk should not take anything
		-> "8/7!p/Q7/8/8/!P7/8/8";
	];
}

#[test]
fn mirrored_punching_down() {
	// TODO decide whether the pawn should die here
	// the rule says "when taking a piece ..." and a mirror take doesn't really take
	// it, it just gets killed, so the pawn shouldn't be killed here.
	// if you want it to die here, you can either reword the rule, or decide that
	// a mirror take is an actual take.
	// (it's unclear right now whether it is an actual take)
	action_sequence![
		"8/q7/8/8/8/8/8/1P6" 5 [RankMirroredTakes, LethalTakeHigherValue] 0;
		w [move "b1a2"] new; // should the pawn die due to this take?
		-> "8/8/8/8/8/8/8/8";
	];
}

// ##############
// # LONG TESTS #
// ##############

#[test]
#[allow(unreachable_code)]
fn long_game0() {
	action_sequence![
		standard 4 [SwapRBMoves, NoTakeSameValue, KingCantTake] 0;
		w [move "e2e4"] new;
		b [move "e7e5"] new;
		w [move "g1f3"] new;
		b [move "d7d6"] same;
		b [force rule 0 BackwardsPawns] new;
		w [move "f1c4"] new;
		b [move "b8c6"] new;
		w [move "c2c3"] same;
		w [force rule 2 KingCastleWithAnything] new;
		b [move "f7f5"] new;
		w [move "d2d3"] new;
		b [move "g8f6"] new;
		w [move "e4e3"] new;
		b [move "d6d5"] same;
		b [force rule 1 ImmortalPawns] new;
		w [move "c4b3"] new;
		b [move "e5e4"] new;
		w [move "f3d4"] same;
		w [force rule 0 EarlyPromote] new;
		b [move "c6d4"] new;
		w [move "c3d4"] new;
		b [move "f5f4"] new;
		w [move "b1c3"] new;
		b [move "c7c5"] same;
		b [force rule 0 KingCantTake] new;
		w [move "f2f3"] new;
		b [move "c5c4"] new;
		w [move "b3a4"] same;
		w [force rule 1 EnPassantableStraights] new;
		b [move "c8d7"] new;
		w [move "d3e4"] new;
		b [move "d5e4"] new;
		w [move "f3e4"] new;
		b [move "d8a5"] same;
		b [force rule 2 ImmortalPawns] new;
		w [move "b2b4"] new;
		b [move "a5b6"] new;
		w [move "e4e5"] same;
		w [force rule 1 SwapRBMoves] new;
		b [move "f6g4"] new;
		w [move "d1g4"] new;
		b [move "f4f3"] new;
		w [move "g4d7"] new;
		b [illegal move "e8d7"] new;
		-> "r3kb1r/pp1!Q2pp/1!q6/4!P3/!B!P!p!P4/2!N1!P!p2/P5PP/R1B1K2R";
	];
}

#[test]
#[allow(unreachable_code)]
fn random_game0() {
	action_sequence![
		standard 4 [EnPassantableStraights, BackwardsPawns, KingCastleWithAnything] 0;
		w [move "e2e4"] new;
		b [move "f7f6"] new;
		-> "rnbqkbnr/ppppp1pp/5!p2/8/4!P3/8/PPPP1PPP/RNBQKBNR";
		w [illegal move "g1f2"] new;
		w [move "f1c4"] new;
		b [move "f6f7"] same;
		b [force rule 2 SwapRBMoves] new;
		w [illegal move "c4e4"] new;
		-> "rnbqkbnr/ppppp!ppp/8/8/2!B1!P3/8/PPPP1PPP/RNBQK1NR";
		w [move "c4d4"] new;
		b [move "g7g6"] new;
		w [move "g1f3"] same;
		w [force rule 1 NoMoveBack] new;
		b [move "h8d4"] new;
		-> "rnbqkbn1/ppppp!p1p/6!p1/8/3!r!P3/5!N2/PPPP1PPP/RNBQK2R";
	];
}

#[test]
#[allow(unreachable_code)]
fn long_game1() {
	action_sequence![
		standard 5 [LethalTakeHigherValue, NoTakeSameValue, NoMoveWithPieceInFront] 0x57e8430b76022a01;
		w [move "e2e4"] new;
		b [move "e7e5"] new;
		w [move "d2d4"] new;
		b [move "d7d5"] same;
		b [force rule 2 EarlyPromote] new;
		w [illegal move "d4e5"] new;
		w [illegal move "e4d5"] new;
		w [move "b1c3"] new;
		b [move "g8f6"] new;
		w [move "f2f3"] new;
		b [move "c7c6"] new;
		w [move "g2g4"] same;
		w [force rule 1 KingCantTake] new;
		b [move "e5d4"] new;
		w [move "d1d4"] new;
		b [move "g7g5"] new;
		w [move "c1g5"] new;
		b [move "c6c5"] same;
		b [force rule 1 NoTakeSameValue] new;
		w [move "d4f6"] new;
		b [illegal move "d8f6"] new;
		b [move "h8g8"] new;
		w [illegal move "f6f6"] new;
		w [move "f6e5"] new;
		b [move "c8e6"] new;
		w [move "g5d8"] same;
		w [force rule 1 EnPassantableStraights] new;
		b [move "b8c6"] new;
		w [move "f1b5"] new;
		b [move "d5c4"] new;
		w [move "e5c7"] new;
		b [move "a8d8"] same;
		b [force rule 0 NoMoveBack] new;
		w [illegal move "c7f4"] new;
		w [move "a1d1"] new;
		b [move "f8d6"] new;
		w [move "c3b5"] new;
		b [move "d8d7"] new;
		w [illegal move "f7f7"] new;
		w [move "b5d6"] same;
		w [force rule 2 SwapRBMoves] new;
		b [move "e6d6"] new;
		w [illegal move "d1d6"] new;
		w [move "c7b8"] new;
		b [illegal move "c6b8"] new;
		b [illegal move "d6b8"] new;
		b [illegal move "d6h2"] new;
		b [illegal move "d7d8"] new;
		b [move "e8e7"] new;
		w [move "b8g8"] new;
		b [move "d6d1"] same;
		b [force rule 1 KingCastleWithAnything] new;
		w [move "e1d1"] new;
		b [move "f7f6"] new;
		w [move "g1e2"] new;
		b [move "d7e6"] new;
		w [illegal move "d1b1"] new;
		w [move "d1f1"] same;
		w [force rule 2 EarlyPromote] new;
		b [move "b7b5"] new;
		w [move "e2c3"] new;
		b [move "a7a6"] new;
		w [illegal move "f1h1"] new;
		w [move "e1d1"] new;
		b [move "c6e5"] same;
		b [force rule 2 NoTakeSameValue] new;
		w [move "f1e2"] new;
		b [move "f6f5"] new;
		w [move "c3d5"] new;
		b [move "e7d6"] new;
		w [move "g8d8"] same;
		w [force rule 0 BishopOneCardinal] new;
		b [move "d6c6"] new;
		w [move "d8c7"] new;
		b [move "c6e6"] new;
		w [move "c7c6"] new;
		-> "8/7p/!p1!Q!r4/1!p!p!N!n!p2/4!P1!P1/5!P2/PPP1!K2P/3!R4";
	];
}

#[test]
#[allow(unreachable_code)]
fn long_game2() {
	action_sequence![
		standard 5 [BishopOneCardinal, KingCantTake, LethalTakeHigherValue] 0x95bcf3fbb50ccdaa;
		w [move "e2e4"] new;
		b [move "b7b6"] new;
		w [move "f1c4"] new;
		b [move "c8b7"] same;
		b [force rule 1 TeleportingKnight] new;
		w [move "d1g4"] new;
		b [illegal move "b8g4"] new;
		b [move "e7e6"] new;
		w [move "d2d3"] new;
		b [move "b8f6"] new;
		w [move "b2b3"] same;
		w [force rule 2 EarlyPromote] new;
		b [move "h7h5"] new;
		w [move "g4f4"] new;
		b [illegal move "f6e4"] new;
		b [move "g7g5"] new;
		w [move "f4e3"] new;
		b [move "f6g4"] same;
		b [force rule 1 NoTakeSameValue] new;
		w [move "e3g5"] new;
		b [move "f8c5"] new;
		w [illegal move "c4c5"] new;
		w [move "h2h3"] new;
		b [illegal move "c5f3"] new;
		b [illegal move "g4f3"] new;
		b [move "g4f2"] new;
		w [move "h1h2"] same;
		w [force rule 2 KingCantTake] new;
		b [move "d8f6"] new;
		w [move "c2c3"] new;
		b [move "f2e4"] new;
		w [move "d3e4"] new;
		b [illegal move "g5f4"] new;
		b [move "f6f2"] same;
		b [force rule 0 EnPassantableStraights] new;
		w [illegal move "g2f3"] new;
		w [illegal move "e1f2"] new;
		w [move "e1d1"] new;
		b [move "f2g1"] new;
		-> "r3k1nr/p!bpp1p2/1!p2!p3/2!b3!Q!p/2!B1!P3/1!P!P4!P/P5P!R/RNB!K2!q1";
		w [move "d1c2"] new;
		b [move "g1c1"] new;
		w [illegal move "g5c1"] new;
		w [illegal move "c2c1"] new;
		w [move "c2d3"] same;
		w [force rule 2 BackwardsPawns] new;
		b [move "c1d1"] new;
		w [move "b1d2"] new;
		b [move "b7e4"] new;
		w [move "d3e4"] new;
		b [move "d1a1"] same;
		b [force rule 2 BishopOneCardinal] new;
		w [move "g2g4"] new;
		b [move "a1g1"] new;
		w [move "d2f3"] new;
		b [move "g1e3"] new;
		w [move "e4e3"] same;
		w [force rule 0 SwapRBMoves] new;
		b [move "c5g5"] new;
		w [move "h2c7"] new;
		b [illegal move "h5g4"] new;
		b [move "d7d5"] new;
		w [move "c4a4"] new;
		b [move "h8c3"] same;
		b [force rule 2 BackwardsPawns] new;
		w [move "c7d6"] new;
		b [move "a8c6"] new;
		w [move "a4a7"] new;
		b [move "b6a7"] new;
		w [move "e3d3"] same;
		w [force rule 1 KingCantTake] new;
		b [move "c6b5"] new;
		w [move "d3e3"] new;
		-> "4k1n1/!p4p2/3!R!p3/1!r1!p2!b!p/6!P1/1!P!r1!K!N1!P/P7/8";
		b [move "g5g4"] new;
		w [move "h3g4"] new;
		b [move "h5g4"] same;
		b [force rule 0 TeleportingKnight] new;
		w [move "e3f2"] new;
		b [move "c3f3"] new;
		w [move "f2e2"] new;
		b [move "g4g3"] new;
		w [move "d6d8"] same;
		w [force rule 2 EnPassantableStraights] new;
		b [move "e8e7"] new;
		w [move "d8g8"] new;
		b [move "f3f2"] new;
		w [move "e2d3"] new;
		b [move "g3g2"] same;
		b [force rule 0 SwapRBMoves] new;
		w [move "d3c3"] new;
		b [move "g2g1"] same;
		b [promote Queen] new;
		w [move "c3b4"] new;
		b [move "g1g8"] new;
		w [move "a2a4"] same;
		w [force rule 1 LethalTakeHigherValue] new;
		b [move "f2e1"] new;
		w [move "b4b5"] new;
		b [move "g8e8"] new;
		w [move "b5c5"] new;
		b [move "f7f5"] same;
		b [force rule 0 KingCantTake] new;
		w [move "a4a5"] new;
		b [move "e1e4"] new;
		w [move "a5a6"] new;
		b [move "e8c6"] new;
		w [illegal move "c5c6"] new;
		w [move "c5d4"] same;
		w [force rule 0 EarlyPromote] new;
		b [move "e4d4"] same;
		w [promote Queen] new; // white promotes here during black's turn
		-> "8/!p3!k3/!Q1!q1!p3/3!p1!p2/8/1!P6/8/8";
	];
}

#[test]
#[allow(unreachable_code)]
fn long_game3() {
	action_sequence![
		standard 5 [BackwardsPawns, NoTakeSameValue, KingCantTake] 0x52cac746643f66df;
		w [move "e2e4"] new;
		b [move "e7e5"] new;
		w [move "g1f3"] new;
		b [move "d7d6"] same;
		b [force rule 2 TeleportingKnight] new;
		w [move "d2d4"] new;
		b [illegal move "e5d4"] new;
		b [move "b8b5"] new;
		w [move "c2c4"] new;
		b [move "b5f4"] new;
		w [illegal move "b1e8"] new;
		w [move "b1g4"] same;
		w [force rule 2 RankMirroredTakes] new;
		b [move "g8f6"] new;
		w [move "c1e3"] new;
		b [move "c8e6"] new;
		w [move "d1a4"] new;
		b [move "c7c6"] same;
		b [force rule 0 EarlyPromote] new;
		w [move "a1d1"] new;
		b [move "f4g2"] new;
		w [illegal move "f1g2"] new;
		w [illegal move "f1g2"] new;
		w [illegal move "f1g2"] new;
		w [illegal move "f1g2"] new;
		w [move "e1d2"] new;
		b [move "e6d7"] new;
		-> "r3kb1r/pp1!b1ppp/2!p!p1!n2/4!p3/!Q1!P!P!P1!N1/4!B!N2/PP3P!nP/3!R1B1R";
	];
}

#[test]
#[allow(unreachable_code)]
fn long_game4() {
	action_sequence![
		standard 5 [LethalTakeHigherValue, KingCastleWithAnything, ImmortalPawns] 0xa435778b7b79e4a2;
		w [move "e2e4"] new;
		b [move "d7d5"] new;
		w [illegal move "e4d5"] new;
		w [move "d2d4"] new;
		b [move "c7c5"] same;
		b [force rule 2 BackwardsPawns] new;
		w [move "d4c5"] new;
		b [move "d5e4"] new;
		w [move "f1b5"] new;
		b [move "b8c6"] new;
		w [move "d1d8"] same;
		w [force rule 2 EnPassantableStraights] new;
		b [move "e8d8"] new;
		w [move "b1c3"] new;
		b [move "d8f8"] new;
		w [move "e1g1"] new;
		b [move "c6d4"] same;
		b [force rule 0 NoTakeSameValue] new;
		w [move "b5e2"] new;
		b [illegal move "c8e5"] new;
		b [move "c8f5"] new;
		w [move "c3e4"] new;
		b [move "d4c2"] new;
		w [move "a1b1"] same;
		w [force rule 2 KingCantTake] new;
		b [move "e8b5"] new;
		w [move "b2b4"] new;
		b [move "a8d8"] new;
		w [move "f1e3"] new;
		b [move "g8f6"] same;
		b [force rule 1 BackwardsPawns] new;
		w [move "b4b3"] new;
		b [move "c2a3"] new;
		w [move "b1b2"] new;
		b [move "b5d3"] new;
		w [move "c5c4"] same;
		w [force rule 2 NoMoveWithPieceInFront] new;
		b [move "d3b1"] new;
		w [illegal move "a2b1"] new;
		w [illegal move "b2b1"] new;
		-> "3!r1!k1r/pp2pppp/5!n2/5!b2/2!P1!N3/!n!P2!N3/P!R2!BPPP/1!bB3!KR";
		w [move "e4g5"] new;
		b [move "g7g6"] new;
		w [illegal move "g5h7"] new;
		w [move "b3b4"] new;
		b [illegal move "a3c4"] new;
		b [illegal move "f6h7"] new;
		b [move "b1e4"] same;
		b [force rule 1 SwapRBMoves] new;
		w [move "f2f4"] new;
		b [move "h7h6"] new;
		w [move "h2h4"] new;
		b [move "d8b6"] new;
		w [move "b2a3"] same;
		w [force rule 1 MovingTogglesVisibility] new;
		b [move "b6b4"] new;
		w [move "a3a7"] new;
		b [move "b4c4"] new;
		w [move "a7a8"] new;
		b [illegal move "f8g7"] new;
		b [move "c4c8"] same;
		b [force rule 2 KingCastleWithAnything] new;
		w [illegal move "a8f8"] new;
		w [move "c1a3"] new;
		b [move "b7b5"] new;
		w [move "g5f3"] new;
		b [move "e4a8"] new;
		w [move "e2b5"] same;
		w [force rule 1 NoMoveBack] new;
		b [move "c8c1"] new;
		w [move "g1f2"] new;
		b [move "f6e4"] new;
		w [move "f2e2"] new;
		b [move "e4g3"] same;
		b [force rule 2 KingCantTake] new;
		w [move "e2d2"] new;
		b [move "g3h1"] new;
		w [move "f3e5"] new;
		b [move "f8g7"] new;
		w [move "g2g4"] same;
		w [force rule 0 LethalTakeHigherValue] new;
		b [move "h8d8"] new;
		w [move "d2c3"] new;
		b [move "f7f6"] new;
		w [move "g4f5"] new;
		b [move "f6e5"] same;
		b [force rule 1 BishopOneCardinal] new;
		w [move "a3c1"] new;
		b [move "d8d3"] new;
		w [move "b5d3"] new;
		b [move "e7e5"] new;
		w [move "f4e5"] same;
		w [force rule 1 RankMirroredTakes] new;
		b [move "g7h7"] new;
		w [move "e5e6"] new;
		b [move "h1f2"] new;
		w [move "e6f7"] new;
		-> "?!b7/7!k/6!p!p/8/7!P/2!K1!N3/P7/8";
		b [move "g6g5"] same;
		b [force rule 2 LethalTakeLowerValue] new;
		w [move "c3d3"] new;
		b [move "g5h4"] new;
		w [move "e3f1"] new;
		b [move "h7g7"] new;
		w [move "a2a4"] same;
		w [force rule 0 MovingTogglesVisibility] new;
		b [move "g7f6"] new;
		w [move "f1d2"] new;
		b [move "f6g5"] new;
		w [move "a4a5"] new;
		b [move "g5g4"] same;
		b [force rule 0 TakingSwaps] new;
		w [move "d2b3"] new;
		-> "?!b7/8/7!p/?!P7/6?!k!p/1?!N1!K4/8/8";
		b [move "h4h3"] new;
		w [move "a5a6"] new;
		b [move "h3h2"] new;
		w [move "b3a1"] same;
		w [force rule 1 FileMirroredTakes] new;
		-> "8/8/?!P6!p/8/6?!k1/3!K4/7!p/?!N7";
		b [move "h2h1"] same;
		// in the original game, the knight at a1 got killed here,
		// but this has since been fixed, and these FENs were adjusted
		-> "8/8/?!P6!p/8/6?!k1/3!K4/8/?!N6!p";
		b [promote Queen] new;
		w [move "a6a7"] new;
		b [move "h6h5"] new;
		w [move "a7a8"] same;
		w [promote Queen] new;
		b [move "h1a8"] same;
		b [force rule 1 RankMirroredTakes] new;
		w [move "h1g1"] new;
		b [move "a8g8"] new;
		w [move "d3e4"] new;
		b [move "g8d8"] new;
		w [move "e4e5"] same;
		w [force rule 2 NoMoveBack] new;
		b [move "d8d6"] new;
		w [move "e5d6"] new;
		b [move "e5d4"] new;
		w [move "d6e7"] new;
		b [move "d4e4"] same;
		b [force rule 0 EnPassantableStraights] new;
		w [move "e7f7"] new;
		b [move "e4c2"] new;
		w [move "f7f8"] new;
		b [move "c2c1"] new;
		w [move "f8g8"] same;
		w [force rule 1 NoMoveWithPieceInFront] new;
		b [move "h5h4"] new;
		w [move "g8f8"] new;
		b [move "h4h3"] new;
		w [move "f8g8"] new;
		b [move "h3h2"] same;
		b [force rule 2 NoTakeSameValue] new;
		w [move "g8g7"] new;
		b [move "h2h1"] same;
		b [promote Queen] new;
		w [move "g7f6"] new;
		b [move "h1f3"] new;
		w [move "f6g5"] same;
		w [force rule 2 MovingTogglesVisibility] new;
		b [move "g4g5"] new;
		-> "8/8/8/6!k1/8/5!q2/8/?!N1!q5";
	];
}
