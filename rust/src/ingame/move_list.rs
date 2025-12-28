use godot::{classes::Control, prelude::*};

#[derive(GodotClass)]
#[class(init, base = Control)]
struct MoveList {
	base: Base<Control>,
}

// TODO
