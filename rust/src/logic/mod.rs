mod board;
mod mov;
mod piece;
mod pos;
mod rule;
mod tests;

use self::mov::{RegularMoveProp, TakingType};
pub use self::{
	board::Board,
	mov::{MateState, Move, MoveProp},
	piece::{Piece, PieceColor, PieceKind},
	pos::Pos,
	rule::{Rule, RuleSet},
};

use rand_chacha::ChaCha12Rng;
use std::{
	borrow::Cow::{self, Borrowed},
	fmt::Debug,
};

pub const BOARD_LEN: usize = 8;

#[derive(Debug, Clone)]
pub struct GameState {
	board: Board,

	// this should only ever be empty temporarily inside some function
	// implementation in this module, never while using the gamestate from outside.
	// DO NOT CHANGE ELEMENT 0 DURING A MOVE
	// you do need to watch out for this being empty inside this module though.
	actions: Vec<Action>,

	rules: RuleSet,
	// this should only ever be used to reroll rules,
	// and should not affect any interaction on the actual board.
	// (actually it can affect legality through a rule change)
	rng: ChaCha12Rng,

	turn_counter: usize,

	last_move: Option<Move>,

	max_reroll_counter: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerColor {
	White,
	Black,
}

impl PlayerColor {
	pub fn opposite(self) -> Self {
		match self {
			Self::White => Self::Black,
			Self::Black => Self::White,
		}
	}

	/// The trivial conversion from a [`PlayerColor`] to a [`PieceColor`].
	/// When using this function, do not make the assumption that these 2 types
	/// have a 1:1 correspondance to each other.
	/// If you want to make that assumption, use [`PieceColor::into_player_color`] instead.
	pub fn into_piece_color(self) -> PieceColor {
		match self {
			Self::White => PieceColor::White,
			Self::Black => PieceColor::Black,
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinState {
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

	fn loses(self, player: PlayerColor) -> bool {
		match player {
			PlayerColor::White => self.white_loses,
			PlayerColor::Black => self.black_loses,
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
}

impl GameState {
	pub fn new(board: Board, max_reroll_counter: usize, rules: RuleSet, rng: ChaCha12Rng) -> Self {
		debug_assert!(max_reroll_counter != 0);
		let actions = get_new_turn_actions(PlayerColor::White, &rules, 0, max_reroll_counter);
		Self {
			board,
			actions,
			rules,
			rng,
			turn_counter: 0,
			last_move: None,
			max_reroll_counter,
		}
	}

	pub fn new_standard(
		max_reroll_counter: usize,
		rules_count: usize,
		enabled_rules: u128,
		mut rng: ChaCha12Rng,
	) -> Self {
		let board = Board::new_standard();
		// in the future, you might want to pass in something else here,
		// to let the player decide which rules should be enabled/disabled.
		// (you can also pass in !0 here. that will do the same thing)
		let rules = RuleSet::new(rules_count, &mut rng, enabled_rules);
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

	pub fn get_all_moves_from(&self, from: Pos, check_legality: bool) -> Vec<(Pos, bool)> {
		mov::get_all_moves_from(Borrowed(self), from, check_legality)
	}
}

// #################
// # DOING ACTIONS #
// #################

pub fn try_move(
	gamestate: Cow<GameState>,
	mov: Move,
	check_legality: bool,
) -> Option<(GameState, ActionResponse, WinState)> {
	let ActionKind::Move {
		added_on_turn_start,
	} = gamestate.current_action().kind
	else {
		panic!("tried to move while the current action was not Move");
	};

	let player = gamestate.get_actionable_player();

	let (win, board, info) =
		mov::try_valid_move(Borrowed(&gamestate.board), mov, player, &gamestate.rules)?;

	let mut gamestate = gamestate.into_owned();
	gamestate.board = board;
	gamestate.last_move = Some(mov);

	gamestate.actions.remove(0);
	if gamestate.rules.has(Rule::PawnWalkExtraMove)
		&& info.from_piece.kind == PieceKind::Pawn
		&& let MoveProp::Regular(RegularMoveProp { taking_type, .. }) = info.prop
		&& let TakingType::Walk = taking_type
		&& added_on_turn_start
	{
		gamestate.actions.insert(
			0,
			Action {
				player,
				kind: ActionKind::Move {
					added_on_turn_start: false,
				},
			},
		);
		gamestate.board.push_future_link(mov.to, info.from_id, true);
	}
	gamestate.insert_promote_actions_at_front();

	if check_legality && (win.loses(player) || mov::was_illegal(Borrowed(&gamestate), player)) {
		return None;
	}

	let response = gamestate.maybe_goto_next_turn();
	Some((gamestate, response, win))
}

pub fn try_promote(
	mut gamestate: GameState,
	promotion_choice: PieceKind,
	check_legality: bool,
) -> Option<(GameState, ActionResponse)> {
	let Action {
		player,
		kind: ActionKind::Promote {
			id_to_promote,
			pos_to_promote: _,
			options,
		},
	} = gamestate.current_action()
	else {
		panic!("tried to promote while the current action was not Promote");
	};
	assert!(options.contains(&promotion_choice));

	let player = *player;

	gamestate
		.board
		.pieces
		.by_id_mut(*id_to_promote)
		.expect("piece to promote should exist")
		.piece_mut()
		.kind = promotion_choice;

	gamestate.actions.remove(0);

	if check_legality && mov::was_illegal(Borrowed(&gamestate), player) {
		return None;
	}

	let response = gamestate.maybe_goto_next_turn();
	Some((gamestate, response))
}

pub fn try_reroll_rule(
	mut gamestate: GameState,
	index: usize,
	check_legality: bool,
) -> Option<(GameState, ActionResponse)> {
	assert!(matches!(
		gamestate.current_action().kind,
		ActionKind::Reroll { .. }
	));

	let player = gamestate.get_actionable_player();

	gamestate.rules.reroll_rule(index, &mut gamestate.rng);
	gamestate
		.rules
		.ensure_correct_rule_count(&mut gamestate.rng);
	gamestate.actions.remove(0);
	gamestate.insert_promote_actions_at_front();

	if check_legality && mov::was_illegal(Borrowed(&gamestate), player) {
		return None;
	}

	let response = gamestate.maybe_goto_next_turn();
	Some((gamestate, response))
}

pub fn peek_next_rule(gamestate: &GameState) -> Rule {
	gamestate.rules.peek_next_rule(&gamestate.rng)
}

// this is used in tests, but the warning still shows up
#[allow(dead_code)]
pub fn try_force_rule(
	mut gamestate: GameState,
	index: usize,
	rule: Rule,
	check_legality: bool,
) -> Option<(GameState, ActionResponse)> {
	assert!(matches!(
		gamestate.current_action().kind,
		ActionKind::Reroll { .. }
	));

	let player = gamestate.get_actionable_player();

	gamestate.rules.vec[index] = rule;
	gamestate
		.rules
		.ensure_correct_rule_count(&mut gamestate.rng);
	gamestate.actions.remove(0);
	gamestate.insert_promote_actions_at_front();

	if check_legality && mov::was_illegal(Borrowed(&gamestate), player) {
		return None;
	}

	let response = gamestate.maybe_goto_next_turn();
	Some((gamestate, response))
}

// #######################
// #                     #
// #######################

impl GameState {
	fn maybe_goto_next_turn(&mut self) -> ActionResponse {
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

	pub fn is_in_check(&self) -> bool {
		mov::is_in_check(Borrowed(self), self.get_actionable_player())
	}

	pub fn calculate_actionable_mate_state(&self) -> MateState {
		mov::calculate_mate_state(Borrowed(self), self.get_actionable_player())
	}
}

fn get_new_turn_actions(
	current_turn: PlayerColor,
	rules: &RuleSet,
	turn_counter: usize,
	max_reroll_counter: usize,
) -> Vec<Action> {
	let move_action = Action::new(
		current_turn,
		ActionKind::Move {
			added_on_turn_start: true,
			// optional: false,
		},
	);
	let mut actions = vec![move_action.clone()];

	if rules.has(Rule::DoubleMoves) {
		actions.push(move_action);
	}

	if rules.count() != 0 {
		let wrapped_turn_counter = turn_counter % (2 * max_reroll_counter);
		if max_reroll_counter == 1
			|| wrapped_turn_counter == (2 * max_reroll_counter) - 2
			|| wrapped_turn_counter == (max_reroll_counter / 2 * 2) - 1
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
