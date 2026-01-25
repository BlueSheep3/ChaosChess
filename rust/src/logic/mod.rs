mod board;
mod mov;
mod piece;
mod pos;
mod rule;
mod tests;

pub use self::{
	board::Board,
	mov::Move,
	piece::{Piece, PieceColor, PieceKind},
	pos::Pos,
	rule::{Rule, RuleSet},
};

use rand_chacha::ChaCha12Rng;
use std::{borrow::Cow::Borrowed, fmt::Debug};

pub const BOARD_LEN: usize = 8;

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

	/// Whether a Reroll action has been added due to a turn end during this turn.
	/// This is typically only set during the last Reroll action.
	/// This ensures that you only add one reroll per turn (ignoring non typical rerolls).
	has_added_reroll_this_turn: bool,

	/// Setting this to `false` will disable all checks of legality of moves.
	/// (Currently there are no checks for legality, so this doesn't do anything)
	check_legality: bool,

	max_reroll_counter: usize,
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
pub struct Action {
	pub player: PlayerColor,
	pub kind: ActionKind,
}

impl Action {
	pub fn new(player: PlayerColor, kind: ActionKind) -> Self {
		Self { player, kind }
	}
}

#[derive(Debug, Clone)]
pub enum ActionKind {
	Move {
		#[allow(dead_code)]
		added_on_turn_start: bool,
		// optional: bool,
	},
	Promote {
		id_to_promote: usize,
		pos_to_promote: Pos,
		// options must never be empty
		options: Vec<PieceKind>,
	},
	Reroll,
}

#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResponse {
	SameTurn,
	NewTurn,
	GameEnd { win_color: Option<PlayerColor> },
}

impl GameState {
	pub fn new(board: Board, max_reroll_counter: usize, rules: RuleSet, rng: ChaCha12Rng) -> Self {
		let actions = get_new_turn_actions(PlayerColor::White, &rules);
		Self {
			board,
			actions,
			rules,
			rng,
			turn_counter: 0,
			has_added_reroll_this_turn: false,
			check_legality: true,
			max_reroll_counter,
		}
	}

	pub fn new_standard(
		max_reroll_counter: usize,
		rules_count: usize,
		mut rng: ChaCha12Rng,
	) -> Self {
		let board = Board::new_standard();
		let rules = RuleSet::new(rules_count, &mut rng);
		Self::new(board, max_reroll_counter, rules, rng)
	}

	pub fn board(&self) -> &Board {
		&self.board
	}

	pub fn rules(&self) -> &RuleSet {
		&self.rules
	}

	pub fn get_actionable_player(&self) -> PlayerColor {
		self.current_action().player
	}

	pub fn get_current_turn_player(&self) -> PlayerColor {
		if self.turn_counter.is_multiple_of(2) {
			PlayerColor::White
		} else {
			PlayerColor::Black
		}
	}

	pub fn is_at_end_of_turn_reroll(&self) -> bool {
		self.has_added_reroll_this_turn
	}

	pub fn current_action(&self) -> &Action {
		&self.actions[0]
	}

	pub fn remaining_actions(&self) -> &Vec<Action> {
		&self.actions
	}

	pub fn get_reroll_counter(&self, player: PlayerColor) -> usize {
		match player {
			PlayerColor::White => (self.turn_counter + 1) % (2 * self.max_reroll_counter) / 2,
			PlayerColor::Black => {
				((self.turn_counter % (2 * self.max_reroll_counter) / 2)
					+ self.max_reroll_counter.div_ceil(2))
					% self.max_reroll_counter
			}
		}
	}

	pub fn get_max_reroll_counter(&self) -> usize {
		self.max_reroll_counter
	}

	pub fn get_turn_counter(&self) -> usize {
		self.turn_counter
	}

	// ############################ DOING ACTIONS ############################

	// does not mutate self, if None is returned
	pub fn try_move(&mut self, mov: Move) -> Option<ActionResponse> {
		assert!(matches!(
			self.current_action().kind,
			ActionKind::Move { .. }
		));

		let (win_state, board) = mov::try_move(
			Borrowed(&self.board),
			mov,
			self.get_actionable_player(),
			&self.rules,
			self.check_legality,
		)?;
		self.board = board;

		self.actions.remove(0);

		let mut promote_actions = mov::find_all_promotable_pieces(&self.board, &self.rules)
			.map(|p| {
				Action::new(
					p.piece().color.into_player_color(),
					ActionKind::Promote {
						id_to_promote: p.id(),
						pos_to_promote: p.pos(),
						options: get_promotion_options(&self.rules),
					},
				)
			})
			.collect::<Vec<_>>();
		promote_actions.append(&mut self.actions);
		self.actions = promote_actions;

		Some(self.on_action_finished())
	}

	pub fn promote(&mut self, promotion_choice: PieceKind) -> ActionResponse {
		let Action {
			player: _,
			kind: ActionKind::Promote {
				id_to_promote,
				pos_to_promote: _,
				options,
			},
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
		self.on_action_finished()
	}

	pub fn reroll_rule(&mut self, index: usize) -> ActionResponse {
		assert!(matches!(self.current_action().kind, ActionKind::Reroll));
		self.rules.reroll_rule(index, &mut self.rng);
		self.actions.remove(0);
		self.on_action_finished()
	}

	// this is used in tests, but the dead_code warning still shows up
	#[allow(dead_code)]
	pub fn force_rule(&mut self, index: usize, rule: Rule) -> ActionResponse {
		assert!(matches!(self.current_action().kind, ActionKind::Reroll));
		self.rules.vec[index] = rule;
		self.actions.remove(0);
		self.on_action_finished()
	}

	// #######################################################################

	fn on_action_finished(&mut self) -> ActionResponse {
		if self.actions.is_empty() {
			let wrapped_turn_counter = self.turn_counter % (2 * self.max_reroll_counter);
			if (wrapped_turn_counter == (2 * self.max_reroll_counter) - 2
				|| wrapped_turn_counter == self.max_reroll_counter / 2 + 1)
				&& !self.has_added_reroll_this_turn
				&& self.rules.count() != 0
			{
				self.actions.push(Action::new(
					self.get_current_turn_player(),
					ActionKind::Reroll,
				));
				self.has_added_reroll_this_turn = true;
				return ActionResponse::SameTurn;
			}

			self.board.move_future_links_to_active();
			self.turn_counter += 1;
			self.actions = get_new_turn_actions(self.get_current_turn_player(), &self.rules);
			self.has_added_reroll_this_turn = false;

			ActionResponse::NewTurn
		} else {
			ActionResponse::SameTurn
		}
	}
}

fn get_new_turn_actions(current_turn: PlayerColor, _rules: &RuleSet) -> Vec<Action> {
	vec![Action::new(
		current_turn,
		ActionKind::Move {
			added_on_turn_start: true,
			// optional: false,
		},
	)]
}

fn get_promotion_options(_rules: &RuleSet) -> Vec<PieceKind> {
	vec![
		PieceKind::Queen,
		PieceKind::Knight,
		PieceKind::Rook,
		PieceKind::Bishop,
	]
}
