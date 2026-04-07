// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

#![cfg(test)]

mod legal;
mod long;
mod random;
mod valid;

use crate::logic::{
	ActionResponse, GameState, MateState, PlayerColor, Rule, RuleSet,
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

// these are a collection of shorthands to be used in the submodules
// of this one, to make writing tests much more concise.
mod prelude {
	pub(super) use super::{
		ActionInfo::*,
		ActionResponse::{NewTurn as New, SameTurn as Same},
		Board,
		Check::{Action as A, Check as C, CheckLegality, Fen as F, Mate as M},
		MateState, Piece, PieceKind,
		PieceKind::*,
		Pieces,
		PlayerColor::{Black as B, White as W},
		Pos,
		Rule::*,
	};

	pub(super) const STANDARD: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";

	pub(super) use super::action_sequence;
}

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
				let c = gamestate.actionable_player();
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
						assert_eq!(
							*response,
							ActionResponse::SameTurn,
							"when you say an action will fail, you should specify that it responds with\n\
							SameTurn, as the failed action will not advance to the next turn (at check {i})"
						);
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
