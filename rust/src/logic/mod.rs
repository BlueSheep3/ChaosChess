mod board;
mod mov;
mod piece;
mod pos;
mod rule;
mod tests;

pub use self::{mov::Move, pos::Pos};

use self::{board::Board, piece::PieceKind, rule::RuleSet};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WinState {
	// it's possible for both players to lose in the same action,
	// but not possible for both to win in the same action
	white_loses: bool,
	black_loses: bool,
}

impl WinState {
	fn new(white_loses: bool, black_loses: bool) -> Self {
		Self {
			white_loses,
			black_loses,
		}
	}

	fn or(self, rhs: Self) -> Self {
		Self {
			white_loses: self.white_loses || rhs.white_loses,
			black_loses: self.black_loses || rhs.black_loses,
		}
	}
}

#[derive(Debug, Clone)]
pub enum Action {
	Move {
		added_on_turn_start: bool,
		// optional: bool,
	},
	Promote {
		id_to_promote: usize,
		// options must never be empty
		options: Vec<PieceKind>,
	},
}

pub enum ActionResponse {
	SameTurn,
	// TODO make rerolls their own action instead of doing this outside the game logic module
	NewTurn { rerolls: Vec<PlayerColor> },
	GameEnd { win_color: Option<PlayerColor> },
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

	pub fn rules_count(&self) -> usize {
		self.rules.count()
	}

	pub fn reroll_rule(&mut self, index: usize) {
		self.rules.reroll_rule(index, &mut self.rng);
	}

	// does not mutate self, if None is returned
	pub fn try_move(&mut self, mov: Move) -> Option<ActionResponse> {
		assert!(matches!(self.current_action(), Action::Move { .. }));

		let (win_state, board) = mov::try_move(
			self.board.clone(),
			mov,
			self.current_player_color(),
			&self.rules,
		)?;
		self.board = board;

		self.actions.remove(0);

		// TODO if a piece is in a position to promote, insert the Promote Action at index 0 here

		Some(self.maybe_goto_next_turn())
	}

	pub fn promote(&mut self, promotion_choice: PieceKind) -> ActionResponse {
		let Action::Promote {
			id_to_promote,
			options,
		} = self.current_action()
		else {
			panic!("tried to promote while the current action was not Promote");
		};
		assert!(options.contains(&promotion_choice));

		self.board
			.pieces
			.by_id_mut(*id_to_promote)
			.expect("piece to promote should exist")
			.piece_mut()
			.kind = promotion_choice;
		self.actions.remove(0);

		// does it make sense to check for promotion again here?
		// it could lead to an infinite loop of always promoting to something

		self.maybe_goto_next_turn()
	}

	fn maybe_goto_next_turn(&mut self) -> ActionResponse {
		if self.actions.is_empty() {
			self.board.move_future_links_to_active();

			self.turn_counter += 1;
			let mut rerolls = Vec::new();
			if self.turn_counter % 8 == 7 {
				rerolls.push(PlayerColor::White);
			} else if self.turn_counter % 8 == 4 {
				rerolls.push(PlayerColor::Black);
			}
			self.actions = get_new_turn_actions(&self.rules);

			ActionResponse::NewTurn { rerolls }
		} else {
			ActionResponse::SameTurn
		}
	}
}

fn get_new_turn_actions(_rules: &RuleSet) -> Vec<Action> {
	vec![Action::Move {
		added_on_turn_start: true,
		// optional: false,
	}]
}
