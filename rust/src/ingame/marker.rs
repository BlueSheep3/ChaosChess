// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use godot::{classes::Sprite2D, prelude::*};

#[derive(GodotClass)]
#[class(init, base = Sprite2D)]
pub struct SquareMarker {
	// dummy default value
	#[init(val = MarkerKind::Link)]
	kind: MarkerKind,

	base: Base<Sprite2D>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
	/// The options you have when making a move.
	Move,
	/// A move that has already been made (both from and to).
	Past,
	/// Something related to being in check (usually at the king).
	Check,
	/// A Link (for example the empty position of an en passant).
	Link,
}

impl SquareMarker {
	pub fn spawn(kind: MarkerKind) -> Gd<Self> {
		let mut node = crate::spawn::<Self>("uid://cx8obrd5k7dep");
		node.bind_mut().kind = kind;
		node.set_self_modulate(get_kind_color(kind));
		node
	}
}

fn get_kind_color(kind: MarkerKind) -> Color {
	match kind {
		MarkerKind::Move => Color::from_rgba(0., 1., 0., 0.4),
		MarkerKind::Past => Color::from_rgba(1., 1., 0., 0.15),
		MarkerKind::Check => Color::from_rgba(1., 0., 0., 0.5),
		MarkerKind::Link => Color::from_rgba(0., 0., 1., 0.3),
	}
}
