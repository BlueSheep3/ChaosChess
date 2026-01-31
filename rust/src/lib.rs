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

mod ingame;
mod logic;
mod macros;

use godot::{
	init::{ExtensionLibrary, gdextension},
	meta::AsArg,
	prelude::*,
};

struct RustExtension;

#[gdextension]
// SAFETY: The example mentioned in `ExtensionLibrary` does this
unsafe impl ExtensionLibrary for RustExtension {}

#[derive(GodotClass)]
#[class(init, base = Node)]
struct Root {
	base: Base<Node>,
}

fn spawn<T>(path: impl AsArg<GString>) -> Gd<T>
where
	T: Inherits<Node>,
{
	let node = load::<PackedScene>(path);
	let node = node.instantiate().unwrap();
	node.cast::<T>()
}

fn queue_free_children(node: &Node) {
	for mut child in node.get_children().iter_shared() {
		child.queue_free();
	}
}
