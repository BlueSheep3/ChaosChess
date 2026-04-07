// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use super::{
	marker::{MarkerKind, SquareMarker},
	piece::{Piece, PromotionPreviewPiece},
};
use crate::{connect_signal, logic, queue_free_children};
use godot::{
	classes::{InputEvent, InputEventMouseButton, InputEventMouseMotion},
	global::MouseButton,
	prelude::*,
};
use rand::SeedableRng as _;
use rand_chacha::ChaCha12Rng;
use std::{collections::HashMap, f32::consts::TAU};

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct Board {
	#[init(node = "Pieces/Normal")]
	piece_parent: OnReady<Gd<Node2D>>,
	#[init(node = "Pieces/Floating")]
	floating_piece_parent: OnReady<Gd<Node2D>>,
	#[init(node = "Pieces/Promoting")]
	promoting_piece_parent: OnReady<Gd<Node2D>>,

	#[init(node = "Markers/Move")]
	move_marker_parent: OnReady<Gd<Node2D>>,
	#[init(node = "Markers/Past")]
	past_marker_parent: OnReady<Gd<Node2D>>,
	#[init(node = "Markers/Check")]
	check_marker_parent: OnReady<Gd<Node2D>>,
	#[init(node = "Markers/Link")]
	link_marker_parent: OnReady<Gd<Node2D>>,

	// dummy empty gamestate
	#[init(val = logic::GameState::new(
		logic::Board::new_empty(),
		5,
		logic::RuleSet::from_parts(Vec::new(), 7),
		ChaCha12Rng::seed_from_u64(0),
	))]
	gamestate: logic::GameState,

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
				if button.get_button_index() == MouseButton::LEFT {
					if button.is_pressed() {
						self.input_press_mouse_button(button.get_position());
					} else if button.is_released() {
						self.input_release_mouse_button(button.get_position());
					}
				}
			},
			motion @ InputEventMouseMotion => {
				self.input_move_mouse(motion.get_position());
			},
		}
	}
}

impl Board {
	// ##################
	// # INPUT HANDLING #
	// ##################

	fn input_press_mouse_button(&mut self, mouse_pos: Vector2) {
		// do not pick up a piece if you already have one
		if self.floating_piece.is_some() {
			return;
		}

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
		self.create_move_markers(pos);
	}

	fn input_release_mouse_button(&mut self, mouse_pos: Vector2) {
		let Some((from, _)) = self.floating_piece.take() else {
			return;
		};
		let local_pos = self.base().to_local(mouse_pos);
		if let Some(to) = local_pos_to_logic_pos(local_pos)
			&& from != to
		{
			let mov = logic::Move::new(from, to);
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

	// #############
	// # PROMOTION #
	// #############

	pub fn start_promotion(&mut self, logic_pos: logic::Pos, options: &[logic::PieceKind]) {
		let pieces = &self.gamestate.board().pieces;
		let mut piece = pieces.get(logic_pos).unwrap().piece;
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
		queue_free_children(&self.promoting_piece_parent);
		self.signals().do_promote().emit(choice, pos);
	}

	// ######################
	// # PIECES AND MARKERS #
	// ######################

	pub fn set_gamestate(&mut self, gamestate: logic::GameState) {
		self.gamestate = gamestate;
	}

	pub fn redraw(&mut self) {
		let pieces = self.base().get_node_as::<Node>("Pieces");
		for pieces in pieces.get_children().iter_shared() {
			queue_free_children(&pieces);
		}
		self.pieces.clear();

		let markers = self.base().get_node_as::<Node>("Markers");
		for markers in markers.get_children().iter_shared() {
			queue_free_children(&markers);
		}

		for piece in self.gamestate.board().pieces.unordered_inst_iter() {
			let mut piece_node = Piece::spawn(piece.piece);
			self.piece_parent.add_child(&piece_node);
			piece_node.set_position(logic_pos_to_local_pos(piece.pos));
			self.pieces.insert(piece.pos, piece_node);
		}

		let active = self.gamestate.board().active_links();
		let future = self.gamestate.board().future_links();
		for link in active.iter().chain(future) {
			let mut marker_node = SquareMarker::spawn(MarkerKind::Link);
			self.link_marker_parent.add_child(&marker_node);
			marker_node.set_position(logic_pos_to_local_pos(link.pos));
		}

		if let Some(mov) = self.gamestate.last_move() {
			let mut create_marker = |pos| {
				let mut marker_node = SquareMarker::spawn(MarkerKind::Past);
				self.past_marker_parent.add_child(&marker_node);
				marker_node.set_position(logic_pos_to_local_pos(pos));
			};

			create_marker(mov.from);
			create_marker(mov.to);
		}

		if self.gamestate.is_in_check() {
			// TODO this currently always places the check marker at the king (or nowhere),
			// when in reality, the reason for being in check may be much more complicated.
			// currently, there is no way to look inside the `is_in_check` process to see
			// why you are in check, so this is just a temporary solution.
			for p in self.gamestate.board().pieces.unordered_inst_iter() {
				let piece = p.piece;
				if piece.kind == logic::PieceKind::King
					&& piece.color.into_player_color() == self.gamestate.actionable_player()
				{
					let mut marker_node = SquareMarker::spawn(MarkerKind::Check);
					self.check_marker_parent.add_child(&marker_node);
					marker_node.set_position(logic_pos_to_local_pos(p.pos));
				}
			}
		}
	}

	fn create_move_markers(&mut self, from: logic::Pos) {
		for (to, would_lose) in self.gamestate.get_all_moves_from(from, true) {
			// placing Check markers is only a temporary thing to do while we still
			// don't have checkmate detection
			let kind = if would_lose {
				MarkerKind::Check
			} else {
				MarkerKind::Move
			};

			let mut marker_node = SquareMarker::spawn(kind);
			self.move_marker_parent.add_child(&marker_node);
			marker_node.set_position(logic_pos_to_local_pos(to));
		}
	}

	// ###############
	// # OTHER STUFF #
	// ###############

	pub fn set_can_move(&mut self, can_move: bool) {
		self.can_move = can_move;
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
