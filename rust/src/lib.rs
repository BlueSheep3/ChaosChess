#![forbid(unsafe_op_in_unsafe_fn)]
#![forbid(clippy::multiple_unsafe_ops_per_block)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![warn(clippy::collection_is_never_read)]
#![warn(clippy::use_self)]
#![warn(clippy::explicit_iter_loop)]
#![warn(clippy::suspicious_operation_groupings)]
#![warn(clippy::wildcard_imports)]
#![warn(clippy::enum_glob_use)]
#![warn(clippy::infinite_loop)]
#![warn(clippy::suspicious_to_owned)]
#![warn(clippy::unused_trait_names)]

mod logic;

use self::logic::{Action, ActionResponse, GameState, Move, Pos};
use godot::{
	init::{ExtensionLibrary, gdextension},
	prelude::*,
};
use rand_chacha::{ChaCha12Rng, rand_core::SeedableRng as _};

struct RustExtension;

#[gdextension]
// SAFETY: The example mentioned in `ExtensionLibrary` does this
unsafe impl ExtensionLibrary for RustExtension {}

#[derive(GodotClass)]
#[class(init, base = Node)]
struct Root {
	base: Base<Node>,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
struct GameHandler {
	#[init(val = GameState::new_standard(3, ChaCha12Rng::from_rng(&mut rand::rng())))]
	gamestate: GameState,

	base: Base<Node>,
}

#[godot_api]
impl INode for GameHandler {
	fn ready(&mut self) {
		godot_print!("{:?}", self.gamestate);
		// TEMP temporary code for testing
		// you should call this with user input every time the user can do something
		self.handle_current_action();
	}
}

impl GameHandler {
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
	}
}
