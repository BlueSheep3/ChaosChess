use super::piece::{Piece, PromotionPreviewPiece};
use crate::{connect_signal, logic};
use godot::{
	classes::{InputEvent, InputEventMouseButton, InputEventMouseMotion},
	prelude::*,
};
use std::{collections::HashMap, f32::consts::TAU};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Board {
	#[init(node = "Pieces")]
	piece_parent: OnReady<Gd<Node2D>>,
	#[init(node = "FloatingPieces")]
	floating_piece_parent: OnReady<Gd<Node2D>>,
	#[init(node = "PromotingPieces")]
	promoting_piece_parent: OnReady<Gd<Node2D>>,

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

	#[signal]
	pub fn do_promote(choice: logic::PieceKind, pos: logic::Pos);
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
					self.input_press_mouse_button(button.get_position());
				} else if button.is_released() {
					self.input_release_mouse_button(button.get_position());
				}
			},
			motion @ InputEventMouseMotion => {
				self.input_move_mouse(motion.get_position());
			},
		}
	}
}

impl Board {
	fn input_press_mouse_button(&mut self, mouse_pos: Vector2) {
		let local_pos = self.base().to_local(mouse_pos);
		let Some(pos) = local_pos_to_logic_pos(local_pos) else {
			return;
		};
		let Some(piece) = self.pieces.get_mut(&pos) else {
			return;
		};
		self.piece_parent.remove_child(&*piece);
		self.floating_piece_parent.add_child(&*piece);
		piece.set_position(local_pos);
		self.floating_piece = Some((pos, piece.clone()));
	}

	fn input_release_mouse_button(&mut self, mouse_pos: Vector2) {
		let Some((from, _)) = self.floating_piece.take() else {
			return;
		};
		let local_pos = self.base().to_local(mouse_pos);
		if let Some(pos) = local_pos_to_logic_pos(local_pos)
			&& from != pos
		{
			let mov = logic::Move::new(from, pos);
			self.signals().do_move().emit(mov);
			return;
		}
		self.redraw();
	}

	fn input_move_mouse(&mut self, mouse_pos: Vector2) {
		if let Some((_, mut floating)) = self.floating_piece.clone() {
			let pos = self.base().to_local(mouse_pos);
			floating.set_position(pos);
		}
	}

	pub fn set_can_move(&mut self, can_move: bool) {
		self.can_move = can_move;
	}

	pub fn start_promotion(&mut self, logic_pos: logic::Pos, options: &[logic::PieceKind]) {
		let mut piece = self.board_state.pieces.get(logic_pos).unwrap().piece();
		let pos = logic_pos_to_local_pos(logic_pos);
		let vec = match piece.color {
			logic::PieceColor::White => Vector2::new(0., -40.),
			logic::PieceColor::Black => Vector2::new(0., 40.),
		};
		for (i, &option) in options.iter().enumerate() {
			piece.kind = option;
			let pos = pos + vec.rotated(TAU * i as f32 / options.len() as f32);
			let mut node = PromotionPreviewPiece::spawn(piece);
			self.promoting_piece_parent.add_child(&node);
			node.set_position(pos);
			connect_signal!(node, pressed, self, move |s| {
				s.finish_promotion(option, logic_pos)
			});
		}
	}

	fn finish_promotion(&mut self, choice: logic::PieceKind, pos: logic::Pos) {
		for mut child in self.promoting_piece_parent.get_children().iter_shared() {
			child.queue_free();
		}
		self.signals().do_promote().emit(choice, pos);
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
		for mut child in self.promoting_piece_parent.get_children().iter_shared() {
			child.queue_free();
		}
		self.pieces.clear();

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
