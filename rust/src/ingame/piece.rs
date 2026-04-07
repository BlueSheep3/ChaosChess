// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use crate::{connect_signal, logic};
use godot::{
	classes::{Area2D, InputEvent, InputEventMouseButton, Sprite2D, Texture2D},
	prelude::*,
};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Piece {
	#[init(node = "Sprite2D")]
	sprite: OnReady<Gd<Sprite2D>>,

	// dummy default value
	#[init(val = logic::Piece::black(logic::PieceKind::King))]
	piece: logic::Piece,

	base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Piece {
	fn ready(&mut self) {
		self.sprite.set_texture(&load_piece_texture(self.piece));
		if !self.piece.visible {
			self.sprite.set_self_modulate(Color::TRANSPARENT_WHITE);
		}
	}
}

impl Piece {
	pub fn spawn(piece: logic::Piece) -> Gd<Self> {
		let mut node = crate::spawn::<Self>("uid://8twuh3lqew6b");
		node.bind_mut().piece = piece;
		node
	}
}

fn load_piece_texture(piece: logic::Piece) -> Gd<Texture2D> {
	let color = match piece.color {
		logic::PieceColor::White => "white",
		logic::PieceColor::Black => "black",
	};
	let kind = match piece.kind {
		logic::PieceKind::Pawn => "pawn",
		logic::PieceKind::Knight => "knight",
		logic::PieceKind::Bishop => "bishop",
		logic::PieceKind::Rook => "rook",
		logic::PieceKind::Queen => "queen",
		logic::PieceKind::King => "king",
	};
	load(&format!("res://sprites/pieces/{color}_{kind}.png"))
}

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct PromotionPreviewPiece {
	#[export]
	piece: OnEditor<Gd<Piece>>,
	#[init(node = "Area2D")]
	area: OnReady<Gd<Area2D>>,

	base: Base<Node2D>,
}

impl PromotionPreviewPiece {
	pub fn spawn(mut piece: logic::Piece) -> Gd<Self> {
		let mut node = crate::spawn::<Self>("uid://cdysve806p3lm");
		// force this piece to be visible, so the selection can be made
		piece.visible = true;
		node.bind_mut().piece.bind_mut().piece = piece;
		node
	}
}

#[godot_api]
impl PromotionPreviewPiece {
	#[signal]
	pub fn pressed();
}

#[godot_api]
impl INode2D for PromotionPreviewPiece {
	fn ready(&mut self) {
		connect_signal!(self.area, input_event, self, Self::on_input_event);
	}
}

impl PromotionPreviewPiece {
	fn on_input_event(&mut self, _viewport: Gd<Node>, event: Gd<InputEvent>, _shape_idx: i64) {
		match_class! { event,
			button @ InputEventMouseButton => {
				if button.is_pressed() {
					self.signals().pressed().emit();
				}
			},
		}
	}
}
