mod board;
mod move_list;
mod piece;
mod rules_list;

use self::{board::Board as VisualBoard, rules_list::RulesList};
use crate::{
	connect_signal,
	logic::{self, ActionKind, ActionResponse, Board, GameState, Move, RuleSet},
};
use godot::{
	classes::{Control, IControl, InputEvent, InputEventKey, Label, PanelContainer, Theme},
	global::Key,
	prelude::*,
};
use rand::RngCore as _;
use rand_chacha::{ChaCha12Rng, rand_core::SeedableRng as _};

#[derive(GodotClass)]
#[class(init, base = Control)]
struct InGame {
	#[init(node = "Board")]
	visual_board: OnReady<Gd<VisualBoard>>,
	#[export]
	rules_list: OnEditor<Gd<RulesList>>,

	#[export]
	white_turn_panel: OnEditor<Gd<PanelContainer>>,
	#[export]
	black_turn_panel: OnEditor<Gd<PanelContainer>>,
	#[export]
	white_reroll_counter: OnEditor<Gd<Label>>,
	#[export]
	black_reroll_counter: OnEditor<Gd<Label>>,

	// dummy empty gamestate
	#[init(val = GameState::new(
		Board::new_empty(),
		5,
		RuleSet::from_vec(Vec::new()),
		ChaCha12Rng::seed_from_u64(0),
	))]
	gamestate: GameState,

	base: Base<Control>,
}

#[godot_api]
impl IControl for InGame {
	fn ready(&mut self) {
		let seed = rand::rng().next_u64();
		self.gamestate = GameState::new_standard(5, 3, ChaCha12Rng::seed_from_u64(seed));

		let mut bind = self.visual_board.bind_mut();
		bind.set_board_state(self.gamestate.board().clone());
		bind.redraw();
		drop(bind);
		connect_signal!(self.visual_board, do_move, self, Self::on_do_move);
		connect_signal!(self.visual_board, do_promote, self, Self::on_do_promote);

		self.rules_list
			.bind_mut()
			.redraw_rules(self.gamestate.rules().clone());
		connect_signal!(self.rules_list, reroll_rule, self, Self::on_reroll_rule);

		self.update_turn_panels();
		self.update_which_action_can_be_done();

		let rules = &self.gamestate.rules().vec;
		let max_reroll = self.gamestate.get_max_reroll_counter();
		godot_print!("standard {max_reroll} {rules:?} 0x{seed:016x};");
	}

	fn input(&mut self, event: Gd<InputEvent>) {
		match_class! { event,
			key @ InputEventKey => {
				if key.is_pressed() && key.get_keycode() == Key::F {
					let fen = self.gamestate.board().pieces.to_fen();
					godot_print!("-> \"{fen}\";");
				}
			},
		}
	}
}

impl InGame {
	fn on_do_move(&mut self, mov: Move) {
		let player = self.actionable_player_letter();
		match self.gamestate.try_move(mov) {
			Some(response) => {
				let response_str = response_string(&response);

				let mut bind = self.visual_board.bind_mut();
				bind.set_board_state(self.gamestate.board().clone());
				bind.redraw();
				drop(bind);
				self.handle_action_response(response);

				godot_print!("{player} [move \"{mov}\"] {response_str};");
			}
			None => {
				self.visual_board.bind_mut().redraw();

				godot_print!("{player} [illegal move \"{mov}\"] new;");
			}
		}
	}

	fn on_reroll_rule(&mut self, index: u32) {
		let player = self.actionable_player_letter();
		let index = index as usize;
		let response = self.gamestate.reroll_rule(index);
		let response_str = response_string(&response);
		self.handle_action_response(response);
		self.rules_list
			.bind_mut()
			.update_rule(index, self.gamestate.rules().vec[index]);

		let rule = self.gamestate.rules().vec[index];
		godot_print!("{player} [force rule {index} {rule:?}] {response_str};");
	}

	fn on_do_promote(&mut self, choice: logic::PieceKind) {
		let player = self.actionable_player_letter();
		let response = self.gamestate.promote(choice);
		let response_str = response_string(&response);
		let mut bind = self.visual_board.bind_mut();
		bind.set_board_state(self.gamestate.board().clone());
		bind.redraw();
		drop(bind);
		self.handle_action_response(response);

		godot_print!("{player} [promote {choice:?}] {response_str};");
	}

	fn handle_action_response(&mut self, response: ActionResponse) {
		match response {
			ActionResponse::SameTurn => (),
			ActionResponse::NewTurn => {
				self.update_turn_panels();
			}
			ActionResponse::GameEnd { win_color } => {
				match win_color {
					Some(color) => godot_print!("{color:?} wins!"),
					None => godot_print!("Stalemate!"),
				}
				// TODO actually trigger some visuals for winning
			}
		}
		self.update_which_action_can_be_done();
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
			ActionKind::Reroll => {
				self.visual_board.bind_mut().set_can_move(false);
				self.rules_list.bind_mut().set_can_reroll(true);

				// normally, the counter just gets reset back to 0 when reaching its maximum,
				// but it looks nicer if it first stays on the maximum, until you reroll something
				if self.gamestate.is_at_end_of_turn_reroll() {
					let max_counter = self.gamestate.get_max_reroll_counter().to_string();
					match self.gamestate.get_current_turn_player() {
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
		self.white_reroll_counter.set_text(
			&self
				.gamestate
				.get_reroll_counter(logic::PlayerColor::White)
				.to_string(),
		);
		self.black_reroll_counter.set_text(
			&self
				.gamestate
				.get_reroll_counter(logic::PlayerColor::Black)
				.to_string(),
		);
		match self.gamestate.get_current_turn_player() {
			logic::PlayerColor::White => {
				self.white_turn_panel
					.set_theme(&load::<Theme>("uid://bhdvcjo5l6rb8"));
				self.black_turn_panel
					.set_theme(&load::<Theme>("uid://3hrixjyc3qa"));
			}
			logic::PlayerColor::Black => {
				self.white_turn_panel
					.set_theme(&load::<Theme>("uid://r8diie66udx2"));
				self.black_turn_panel
					.set_theme(&load::<Theme>("uid://bvyyvml0r4ngn"));
			}
		}
	}

	fn actionable_player_letter(&self) -> char {
		match self.gamestate.get_actionable_player() {
			logic::PlayerColor::White => 'w',
			logic::PlayerColor::Black => 'b',
		}
	}
}

fn response_string(response: &ActionResponse) -> &'static str {
	match response {
		ActionResponse::SameTurn => "same",
		ActionResponse::NewTurn => "new",
		ActionResponse::GameEnd { .. } => "end",
	}
}
