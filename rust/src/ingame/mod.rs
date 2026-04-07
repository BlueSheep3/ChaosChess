// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

mod board;
mod game_history;
mod marker;
mod piece;
mod rules_list;

use self::{
	board::Board as VisualBoard,
	game_history::{GameHistory, PastAction},
	rules_list::RulesList,
};
use crate::{
	connect_signal,
	logic::{self, ActionKind, ActionResponse, Board, GameState, Move, RuleSet},
};
use godot::{
	classes::{Control, IControl, InputEvent, InputEventKey, Label, PanelContainer, Theme},
	global::Key,
	prelude::*,
};
use rand::{Rng as _, SeedableRng as _};
use rand_chacha::ChaCha12Rng;
use std::borrow::Cow::Borrowed;

#[derive(GodotClass)]
#[class(init, base = Control)]
struct InGame {
	#[init(node = "Board")]
	visual_board: OnReady<Gd<VisualBoard>>,
	#[export]
	rules_list: OnEditor<Gd<RulesList>>,
	#[export]
	game_history: OnEditor<Gd<GameHistory>>,

	#[export]
	white_turn_panel: OnEditor<Gd<PanelContainer>>,
	#[export]
	black_turn_panel: OnEditor<Gd<PanelContainer>>,
	#[export]
	white_reroll_counter: OnEditor<Gd<Label>>,
	#[export]
	black_reroll_counter: OnEditor<Gd<Label>>,

	#[export]
	game_end_label: OnEditor<Gd<Label>>,

	// dummy empty gamestate
	#[init(val = GameState::new(
		Board::new_empty(),
		5,
		RuleSet::from_parts(Vec::new(), 7),
		ChaCha12Rng::seed_from_u64(0),
	))]
	gamestate: GameState,

	base: Base<Control>,
}

#[godot_api]
impl IControl for InGame {
	fn ready(&mut self) {
		let enabled_rules = RuleSet::DEFAULT_CURRENT_ENABLED;
		let mut seed;
		let mut failsafe = 0;
		loop {
			seed = rand::rng().next_u64();
			let rng = ChaCha12Rng::seed_from_u64(seed);
			self.gamestate = GameState::new_standard(5, 3, enabled_rules, rng);

			// guarantees that the start of the game is not mate
			if self.gamestate.calculate_actionable_mate_state() == logic::MateState::None {
				break;
			}

			// if you have a specific set of rules enabled, it might be that all
			// possible rule sets end up being mate, so hitting this failsafe
			// is reasonably possible
			failsafe += 1;
			if failsafe > 32 {
				// this is only a warning because the game can handle this case properly,
				// it just sucks gameplay-wise to start in a mate.
				godot_warn!("couldn't find a set of rules that doesn't start in a mate");
				break;
			}
		}

		let mut bind = self.visual_board.bind_mut();
		bind.set_gamestate(self.gamestate.clone());
		bind.redraw();
		drop(bind);
		connect_signal!(self.visual_board, do_move, self, Self::on_do_move);
		connect_signal!(self.visual_board, do_promote, self, Self::on_do_promote);

		self.rules_list
			.bind_mut()
			.redraw_rules(self.gamestate.rules());
		connect_signal!(self.rules_list, reroll_rule, self, Self::on_reroll_rule);

		self.update_turn_panels();
		self.update_which_action_can_be_done_respecting_mate();

		let mut history = self.game_history.bind_mut();
		history.finish_turn(0);
		history.update_remaining_future_actions(self.gamestate.remaining_actions());
		drop(history);

		let rules = &self.gamestate.rules().vec;
		let max_reroll = self.gamestate.get_max_reroll_counter();
		godot_print!(
			"(STANDARD, {max_reroll}, 0x{seed:016x}, 0x{enabled_rules:x}, true),\n&{rules:?},\nBox::new(["
		);
	}

	fn input(&mut self, event: Gd<InputEvent>) {
		match_class! { event,
			key @ InputEventKey => {
				if !key.is_pressed() {
					return;
				}
				if key.get_keycode() == Key::F {
					let fen = self.gamestate.board().pieces.to_fen();
					godot_print!("F(\"{fen}\"),");
				} else if key.get_keycode() == Key::C {
					let is_in_check = self.gamestate.is_in_check();
					godot_print!("C({is_in_check}),");
				} else if key.get_keycode() == Key::M {
					let mate_state = self.gamestate.calculate_actionable_mate_state();
					godot_print!("M(MateState::{mate_state:?}),");
				}
			},
		}
	}
}

impl InGame {
	fn on_do_move(&mut self, mov: Move) {
		let player = self.actionable_player_letter();

		let piece_kind = self
			.gamestate
			.board()
			.pieces
			.get(mov.from)
			.map(|p| p.piece.kind);

		match logic::try_move(Borrowed(&self.gamestate), mov, true) {
			Some((gamestate, response, _)) => {
				self.gamestate = gamestate;
				let response_str = response_string(&response);

				self.game_history
					.bind_mut()
					.perform_action(PastAction::Move(mov, piece_kind.unwrap()));
				self.handle_action_response(response);

				godot_print!("A({player}, Mov(\"{mov}\"), {response_str}, true),");
			}
			None => {
				self.visual_board.bind_mut().redraw();

				godot_print!("A({player}, Mov(\"{mov}\"), Same, false),");
			}
		}
	}

	fn on_reroll_rule(&mut self, index: u32) {
		let player = self.actionable_player_letter();
		let index = index as usize;
		let prev_rule = self.gamestate.rules().vec[index];
		match logic::try_reroll_rule(self.gamestate.clone(), index, true) {
			Some((gamestate, response)) => {
				self.gamestate = gamestate;
				let response_str = response_string(&response);
				let new_rule = self.gamestate.rules().vec[index];

				self.game_history
					.bind_mut()
					.perform_action(PastAction::Reroll {
						from: prev_rule,
						to: new_rule,
					});
				self.handle_action_response(response);
				self.rules_list
					.bind_mut()
					.redraw_rules(self.gamestate.rules());

				godot_print!("A({player}, Reroll({index}, {new_rule:?}), {response_str}, true),");
			}

			None => {
				let rule = logic::peek_next_rule(&self.gamestate);
				godot_print!("A({player}, Reroll({index}, {rule:?}), Same, false),");
			}
		}
	}

	fn on_do_promote(&mut self, choice: logic::PieceKind, pos: logic::Pos) {
		let player = self.actionable_player_letter();
		match logic::try_promote(self.gamestate.clone(), choice, true) {
			Some((gamestate, response)) => {
				self.gamestate = gamestate;
				let response_str = response_string(&response);

				self.game_history
					.bind_mut()
					.perform_action(PastAction::Promote { pos, choice });
				self.handle_action_response(response);

				godot_print!("A({player}, Promote({choice:?}), {response_str}, true),");
			}

			None => {
				godot_print!("A({player}, Promote({choice:?}), Same, false),");
			}
		}
	}

	fn handle_action_response(&mut self, response: ActionResponse) {
		match response {
			ActionResponse::SameTurn => (),
			ActionResponse::NewTurn => {
				self.update_turn_panels();
				self.game_history
					.bind_mut()
					.finish_turn(self.gamestate.get_turn_counter());
			}
		}
		self.game_history
			.bind_mut()
			.update_remaining_future_actions(self.gamestate.remaining_actions());

		let mut bind = self.visual_board.bind_mut();
		bind.set_gamestate(self.gamestate.clone());
		bind.redraw();
		drop(bind);

		self.update_which_action_can_be_done_respecting_mate();
	}

	fn update_which_action_can_be_done_respecting_mate(&mut self) {
		match self.gamestate.calculate_actionable_mate_state() {
			logic::MateState::None => {
				// this must only be done when not in checkmate/stalemate,
				// because this may trigger a promotion, which cannot be
				// cancelled as easily as the others
				self.update_which_action_can_be_done();
			}
			logic::MateState::Checkmate => {
				// disable all input methods
				self.visual_board.bind_mut().set_can_move(false);
				self.rules_list.bind_mut().set_can_reroll(false);

				// set game end text
				let player = self.gamestate.actionable_player().opposite();
				self.game_end_label
					.set_text(&format!("{player:?} wins by Checkmate!"));
			}
			logic::MateState::Stalemate => {
				// disable all input methods
				self.visual_board.bind_mut().set_can_move(false);
				self.rules_list.bind_mut().set_can_reroll(false);

				// set game end text
				self.game_end_label.set_text("Stalemate!");
			}
		}
	}

	fn update_which_action_can_be_done(&mut self) {
		match &self.gamestate.current_action().kind {
			ActionKind::Move { .. } => {
				self.visual_board.bind_mut().set_can_move(true);
				self.rules_list.bind_mut().set_can_reroll(false);
			}
			ActionKind::Promote {
				id_to_promote: _,
				pos_to_promote,
				options,
			} => {
				self.visual_board.bind_mut().set_can_move(false);
				self.rules_list.bind_mut().set_can_reroll(false);
				self.visual_board
					.bind_mut()
					.start_promotion(*pos_to_promote, options);
			}
			ActionKind::Reroll { is_end_of_turn } => {
				self.visual_board.bind_mut().set_can_move(false);
				self.rules_list.bind_mut().set_can_reroll(true);

				// normally, the counter just gets reset back to 0 when reaching its maximum,
				// but it looks nicer if it first stays on the maximum, until you reroll something

				// UPDATE: Im not sure i actually want this.
				// Especially now that the reroll action is displayed before you reroll,
				// it feels kind of weird to fake the counter to be something that it really isnt.
				// The original motivation was also that it would reset to 0 while you were
				// rerolling, which hasnt been the case anymore for a long time now.

				// ALSO, the counter that is currently shown doesnt mean much.
				// It might be better to replace it with a counter telling you how many
				// turns are remaining until you can reroll.
				// TODO maybe implement this

				if *is_end_of_turn {
					let max_counter = self.gamestate.get_max_reroll_counter().to_string();
					match self.gamestate.current_turn_player() {
						logic::PlayerColor::White => {
							self.white_reroll_counter.set_text(&max_counter);
						}
						logic::PlayerColor::Black => {
							self.black_reroll_counter.set_text(&max_counter);
						}
					}
				}
			}
		}
	}

	fn update_turn_panels(&mut self) {
		use logic::PlayerColor::{Black as B, White as W};

		self.white_reroll_counter
			.set_text(&self.gamestate.get_reroll_counter(W).to_string());
		self.black_reroll_counter
			.set_text(&self.gamestate.get_reroll_counter(B).to_string());

		let current_player = self.gamestate.current_turn_player();
		self.white_turn_panel
			.set_theme(&get_player_panel_theme(W, current_player == W));
		self.black_turn_panel
			.set_theme(&get_player_panel_theme(B, current_player == B));
	}

	fn actionable_player_letter(&self) -> char {
		match self.gamestate.actionable_player() {
			logic::PlayerColor::White => 'W',
			logic::PlayerColor::Black => 'B',
		}
	}
}

fn response_string(response: &ActionResponse) -> &'static str {
	match response {
		ActionResponse::SameTurn => "Same",
		ActionResponse::NewTurn => "New",
	}
}

fn get_player_panel_theme(player: logic::PlayerColor, is_active: bool) -> Gd<Theme> {
	use logic::PlayerColor as C;
	match (player, is_active) {
		(C::White, true) => load::<Theme>("uid://bhdvcjo5l6rb8"),
		(C::White, false) => load::<Theme>("uid://r8diie66udx2"),
		(C::Black, true) => load::<Theme>("uid://bvyyvml0r4ngn"),
		(C::Black, false) => load::<Theme>("uid://3hrixjyc3qa"),
	}
}
