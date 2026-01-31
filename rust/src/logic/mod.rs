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

	last_move: Option<Move>,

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
	Reroll {
		/// Whether this reroll is the typical reroll that is added when your turn ends.
		is_end_of_turn: bool,
	},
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
		let actions = get_new_turn_actions(PlayerColor::White, &rules, 0, max_reroll_counter);
		Self {
			board,
			actions,
			rules,
			rng,
			turn_counter: 0,
			last_move: None,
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

	pub fn current_action(&self) -> &Action {
		&self.actions[0]
	}

	pub fn remaining_actions(&self) -> &Vec<Action> {
		&self.actions
	}

	pub fn last_move(&self) -> Option<Move> {
		self.last_move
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
		self.last_move = Some(mov);

		self.actions.remove(0);

		self.insert_promote_actions_at_front();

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
		assert!(matches!(
			self.current_action().kind,
			ActionKind::Reroll { .. }
		));

		self.rules.reroll_rule(index, &mut self.rng);
		self.actions.remove(0);
		self.insert_promote_actions_at_front();
		self.on_action_finished()
	}

	// this is used in tests, but the dead_code warning still shows up
	#[allow(dead_code)]
	pub fn force_rule(&mut self, index: usize, rule: Rule) -> ActionResponse {
		assert!(matches!(
			self.current_action().kind,
			ActionKind::Reroll { .. }
		));

		self.rules.vec[index] = rule;
		self.actions.remove(0);
		self.insert_promote_actions_at_front();
		self.on_action_finished()
	}

	// #######################################################################

	fn on_action_finished(&mut self) -> ActionResponse {
		if self.actions.is_empty() {
			self.board.move_future_links_to_active();
			self.turn_counter += 1;

			self.actions = get_new_turn_actions(
				self.get_current_turn_player(),
				&self.rules,
				self.turn_counter,
				self.max_reroll_counter,
			);

			ActionResponse::NewTurn
		} else {
			ActionResponse::SameTurn
		}
	}

	fn insert_promote_actions_at_front(&mut self) {
		let mut promote_actions = mov::find_all_promotable_pieces(&self.board, &self.rules)
			.into_iter()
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
	}

	pub fn get_all_moves_from(&self, from: Pos) -> Vec<(Pos, bool)> {
		mov::get_all_moves_from(
			Borrowed(&self.board),
			from,
			self.get_actionable_player(),
			&self.rules,
			self.check_legality,
		)
	}
}

fn get_new_turn_actions(
	current_turn: PlayerColor,
	rules: &RuleSet,
	turn_counter: usize,
	max_reroll_counter: usize,
) -> Vec<Action> {
	let mut actions = vec![Action::new(
		current_turn,
		ActionKind::Move {
			added_on_turn_start: true,
			// optional: false,
		},
	)];

	if rules.count() != 0 {
		let wrapped_turn_counter = turn_counter % (2 * max_reroll_counter);
		if wrapped_turn_counter == (2 * max_reroll_counter) - 2
			|| wrapped_turn_counter == max_reroll_counter / 2 + 1
		{
			actions.push(Action::new(
				current_turn,
				ActionKind::Reroll {
					is_end_of_turn: true,
				},
			));
		}
	}

	actions
}

fn get_promotion_options(_rules: &RuleSet) -> Vec<PieceKind> {
	vec![
		PieceKind::Queen,
		PieceKind::Knight,
		PieceKind::Rook,
		PieceKind::Bishop,
	]
}
