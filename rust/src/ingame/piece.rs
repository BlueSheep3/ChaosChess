use crate::logic;
use godot::{
	classes::{PackedScene, Sprite2D, Texture2D},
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
	}
}

impl Piece {
	pub fn spawn(piece: logic::Piece) -> Gd<Self> {
		let node = load::<PackedScene>("uid://8twuh3lqew6b");
		let node = node.instantiate().unwrap();
		let mut node = node.cast::<Self>();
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
