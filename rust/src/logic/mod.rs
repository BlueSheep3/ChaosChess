mod board;
mod mov;
mod piece;
mod pos;
mod rule;

pub use self::{mov::Move, pos::Pos};

use self::{board::Board, rule::RuleSet};
use rand_chacha::ChaCha12Rng;
use std::fmt::Debug;

const BOARD_LEN: usize = 8;

#[derive(Debug, Clone)]
pub struct GameState {
	board: Board,

	// this should only ever be empty temporarily inside some function
	// implementation in this module, never while using the gamestate from outside.
	// DO NOT CHANGE ELEMENT 0 DURING A MOVE
	actions: Vec<Action>,

	rules: RuleSet,
	// this should only ever be used to reroll rules,
	// and should not affect any interaction on the actual board.
	// (actually it can affect legality through a rule change)
	rng: ChaCha12Rng,

	turn_counter: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerColor {
	White,
	Black,
}

#[derive(Debug, Clone)]
pub enum Action {
	Move {
		added_on_turn_start: bool,
		// optional: bool,
	},
	Promote, // TODO actually implement this correctly
}

pub enum MoveResponse {
	SameTurn,
	NewTurn { rerolls: Vec<PlayerColor> },
}

impl GameState {
	pub fn new_standard(rules_count: usize, mut rng: ChaCha12Rng) -> Self {
		let board = Board::new_standard();
		let rules = RuleSet::new(rules_count, &mut rng);
		let actions = get_new_turn_actions(&rules);

		Self {
			board,
			actions,
			rules,
			rng,
			turn_counter: 0,
		}
	}

	pub fn current_player_color(&self) -> PlayerColor {
		if self.turn_counter.is_multiple_of(2) {
			PlayerColor::White
		} else {
			PlayerColor::Black
		}
	}

	pub fn current_action(&self) -> &Action {
		&self.actions[0]
	}

	// does not mutate self, if None is returned
	pub fn try_move(&mut self, mov: Move) -> Option<MoveResponse> {
		assert!(matches!(self.current_action(), Action::Move { .. }));

		let new_board = mov::try_move(self.board.clone(), &self.rules, mov)?;
		self.board = new_board;

		self.actions.remove(0);

		// TODO if a piece is in a position to promote, insert the Promote Action at index 0 here

		if self.actions.is_empty() {
			self.turn_counter += 1;
			let mut rerolls = Vec::new();
			if self.turn_counter % 8 == 7 {
				rerolls.push(PlayerColor::White);
			} else if self.turn_counter % 8 == 4 {
				rerolls.push(PlayerColor::Black);
			}
			self.actions = get_new_turn_actions(&self.rules);

			Some(MoveResponse::NewTurn { rerolls })
		} else {
			Some(MoveResponse::SameTurn)
		}
	}

	pub fn rules_count(&self) -> usize {
		self.rules.count()
	}

	pub fn reroll_rule(&mut self, index: usize) {
		self.rules.reroll_rule(index, &mut self.rng);
	}
}

fn get_new_turn_actions(_rules: &RuleSet) -> Vec<Action> {
	vec![Action::Move {
		added_on_turn_start: true,
		// optional: false,
	}]
}
