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

use self::logic::{Action, Move, MoveResponse, Pos};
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

#[godot_api]
impl INode for Root {
	fn ready(&mut self) {
		let rng = ChaCha12Rng::from_rng(&mut rand::rng());
		let mut gamestate = logic::GameState::new_standard(3, rng);

		match gamestate.current_action() {
			Action::Move {
				added_on_turn_start: _,
			} => {
				let mov = Move::new(Pos::new_const::<4, 1>(), Pos::new_const::<4, 3>());
				if let Some(response) = gamestate.try_move(mov)
					&& let MoveResponse::NewTurn { rerolls } = response
				{
					for _reroll in rerolls {
						// TODO actually get player input
						gamestate.reroll_rule(0);
					}
				}
			}
			Action::Promote => {
				todo!()
			}
		}
	}
}
