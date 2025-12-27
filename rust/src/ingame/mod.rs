mod board;
mod piece;
mod rules_list;

use self::{board::Board as VisualBoard, rules_list::RulesList};
use crate::logic::{Action, ActionResponse, GameState, Move, Pos};
use godot::{
	classes::{Control, IControl},
	prelude::*,
};
use rand_chacha::{ChaCha12Rng, rand_core::SeedableRng as _};

#[derive(GodotClass)]
#[class(init, base = Control)]
struct InGame {
	#[init(node = "Board")]
	visual_board: OnReady<Gd<VisualBoard>>,
	#[export]
	rules_list: OnEditor<Gd<RulesList>>,

	#[init(val = GameState::new_standard(3, ChaCha12Rng::from_rng(&mut rand::rng())))]
	gamestate: GameState,

	base: Base<Control>,
}

#[godot_api]
impl IControl for InGame {
	fn ready(&mut self) {
		let mut bind = self.visual_board.bind_mut();
		bind.set_board_state(self.gamestate.board().clone());
		bind.redraw();
		drop(bind);
		self.visual_board
			.signals()
			.do_move()
			.connect_other(self, Self::on_do_move);

		self.rules_list
			.bind_mut()
			.redraw_rules(self.gamestate.rules().clone());
		self.rules_list
			.signals()
			.reroll_rule()
			.connect_other(self, Self::on_reroll_rule);

		self.update_which_action_can_be_done();
	}
}

impl InGame {
	fn on_do_move(&mut self, mov: Move) {
		match self.gamestate.try_move(mov) {
			Some(response) => {
				self.handle_action_response(response);
				let mut bind = self.visual_board.bind_mut();
				bind.set_board_state(self.gamestate.board().clone());
				bind.redraw();
			}
			None => {
				godot_warn!("cannot make the move {mov:?}");
				self.visual_board.bind_mut().redraw();
			}
		}
	}

	fn on_reroll_rule(&mut self, index: u32) {
		let index = index as usize;
		let response = self.gamestate.reroll_rule(index);
		self.handle_action_response(response);
		self.rules_list
			.bind_mut()
			.update_rule(index, self.gamestate.rules().as_vec()[index]);
	}

	fn handle_current_action(&mut self) {
		match self.gamestate.current_action() {
			Action::Move {
				added_on_turn_start: _,
			} => {
				// TODO get player input
				let mov = Move::new(Pos::new_const::<4, 1>(), Pos::new_const::<4, 3>());
				match self.gamestate.try_move(mov) {
					Some(response) => self.handle_action_response(response),
					None => godot_warn!("cannot make the move {mov:?}"),
				}
			}
			Action::Promote {
				id_to_promote,
				options,
			} => {
				// TODO get player input
				let choice = options[0];
				let response = self.gamestate.promote(choice);
				self.handle_action_response(response);
			}
			Action::Reroll => {
				// TODO get player input
				let response = self.gamestate.reroll_rule(0);
				self.handle_action_response(response);
			}
		}
	}

	fn handle_action_response(&mut self, response: ActionResponse) {
		match response {
			ActionResponse::SameTurn => (),
			ActionResponse::NewTurn => {
				// TODO some visuals i think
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
		match self.gamestate.current_action() {
			Action::Move { .. } => {
				self.visual_board.bind_mut().set_can_move(true);
				self.rules_list.bind_mut().set_can_reroll(false);
			}
			Action::Promote { .. } => todo!(),
			Action::Reroll => {
				self.visual_board.bind_mut().set_can_move(false);
				self.rules_list.bind_mut().set_can_reroll(true);
			}
		}
	}
}
