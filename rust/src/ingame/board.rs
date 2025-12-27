use super::piece::Piece;
use crate::logic;
use godot::{
	classes::{InputEvent, InputEventMouseButton, InputEventMouseMotion},
	prelude::*,
};
use std::collections::HashMap;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Board {
	#[init(node = "Pieces")]
	piece_parent: OnReady<Gd<Node2D>>,
	#[init(node = "FloatingPieces")]
	floating_piece_parent: OnReady<Gd<Node2D>>,

	#[init(val = logic::Board::new_empty())]
	board_state: logic::Board,
	pieces: HashMap<logic::Pos, Gd<Piece>>,
	floating_piece: Option<(logic::Pos, Gd<Piece>)>,
	can_move: bool,

	base: Base<Node2D>,
}

#[godot_api]
impl Board {
	#[signal]
	pub fn do_move(mov: logic::Move);
}

#[godot_api]
impl INode2D for Board {
	fn input(&mut self, event: Gd<InputEvent>) {
		if !self.can_move {
			return;
		}
		match_class! { event,
			button @ InputEventMouseButton => {
				if button.is_pressed() {
					let local_pos = self.base().to_local(button.get_position());
					let Some(pos) = local_pos_to_logic_pos(local_pos) else { return };
					let Some(piece) = self.pieces.get_mut(&pos) else { return };
					self.piece_parent.remove_child(&*piece);
					self.floating_piece_parent.add_child(&*piece);
					piece.set_position(local_pos);
					self.floating_piece = Some((pos, piece.clone()));
				} else if button.is_released() && let Some((from, _)) = self.floating_piece.take() {
					let local_pos = self.base().to_local(button.get_position());
					let Some(pos) = local_pos_to_logic_pos(local_pos) else {
						godot_print!("released the piece out of bounds");
						self.redraw();
						return;
					};
					godot_print!("moving piece from {from} to {pos}...");
					let mov = logic::Move::new(from, pos);
					self.signals().do_move().emit(mov);
				}
			},
			motion @ InputEventMouseMotion => {
				if let Some((_, mut floating)) = self.floating_piece.clone() {
					let pos = self.base().to_local(motion.get_position());
					floating.set_position(pos);
				}
			},
			_ => (),
		}
	}
}

impl Board {
	pub fn set_can_move(&mut self, can_move: bool) {
		self.can_move = can_move;
	}

	pub fn set_board_state(&mut self, board: logic::Board) {
		self.board_state = board;
	}

	pub fn redraw(&mut self) {
		for mut child in self.piece_parent.get_children().iter_shared() {
			child.queue_free();
		}
		for mut child in self.floating_piece_parent.get_children().iter_shared() {
			child.queue_free();
		}

		for piece in self.board_state.pieces.unordered_inst_iter() {
			let mut piece_node = Piece::spawn(piece.piece());
			self.piece_parent.add_child(&piece_node);
			piece_node.set_position(logic_pos_to_local_pos(piece.pos()));
			self.pieces.insert(piece.pos(), piece_node);
		}
	}
}

fn logic_pos_to_local_pos(pos: logic::Pos) -> Vector2 {
	let pos = Vector2::new(pos.x() as f32, pos.y() as f32);
	let mut pos = (pos - Vector2::splat(3.5)) * 50.;
	pos.y = -pos.y;
	pos
}

fn local_pos_to_logic_pos(mut pos: Vector2) -> Option<logic::Pos> {
	pos.y = -pos.y;
	let pos = pos / 50. + Vector2::splat(4.);
	let pos = pos.floor();
	let pos = Vector2i::new(pos.x as i32, pos.y as i32);

	logic::Pos::from_i32(pos.x, pos.y)
}
