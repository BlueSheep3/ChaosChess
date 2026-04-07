// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use super::{PlayerColor, Rule, board::PieceInst, mov::get_rank, rule::RuleSet};
use godot::prelude::GodotConvert;

#[derive(Debug, Clone, Copy)]
pub struct Piece {
	pub kind: PieceKind,
	pub color: PieceColor,
	pub has_moved: bool,
	pub visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, GodotConvert)]
#[godot(via = u8)]
pub enum PieceKind {
	Pawn,
	Knight,
	Bishop,
	Rook,
	Queen,
	King,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceColor {
	// the variant "Gray" may be added in the future,
	// if a piece that belongs to neither player gets added
	White,
	Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PieceValue(u8);

impl PieceValue {
	pub const INFINITY: Self = Self(u8::MAX);
}

impl PieceInst {
	pub fn get_value(self, rules: &RuleSet) -> PieceValue {
		use PieceKind as K;

		let mut piece = self.piece;

		if rules.has(Rule::KingQueenSwapValue) {
			match piece.kind {
				K::Queen => piece.kind = K::King,
				K::King => piece.kind = K::Queen,
				_ => (),
			}
		}

		if rules.has(Rule::PawnRankValueMoves) && piece.kind == K::Pawn {
			// rank is 0 indexed, but the rule is based on 1 indexed rank
			return PieceValue(get_rank(self.pos.y(), piece.color) + 1);
		}

		piece.kind.get_usual_value()
	}
}

impl Piece {
	pub const fn white(kind: PieceKind) -> Self {
		Self {
			kind,
			color: PieceColor::White,
			has_moved: false,
			visible: true,
		}
	}

	pub const fn black(kind: PieceKind) -> Self {
		Self {
			kind,
			color: PieceColor::Black,
			has_moved: false,
			visible: true,
		}
	}

	pub const fn to_fen_char(self) -> char {
		let uppercase = self.kind.to_uppercase_fen_char();
		match self.color {
			PieceColor::White => uppercase,
			PieceColor::Black => uppercase.to_ascii_lowercase(),
		}
	}

	pub const fn from_fen_char(c: char, has_moved: bool, visible: bool) -> Option<Self> {
		let kind = match c.to_ascii_lowercase() {
			'p' => PieceKind::Pawn,
			'n' => PieceKind::Knight,
			'b' => PieceKind::Bishop,
			'r' => PieceKind::Rook,
			'q' => PieceKind::Queen,
			'k' => PieceKind::King,
			_ => return None,
		};
		let color = if c.is_uppercase() {
			PieceColor::White
		} else {
			PieceColor::Black
		};
		Some(Self {
			kind,
			color,
			has_moved,
			visible,
		})
	}
}

impl PieceKind {
	pub const fn get_usual_value(self) -> PieceValue {
		use PieceValue as V;
		match self {
			Self::Pawn => V(1),
			Self::Knight => V(3),
			Self::Bishop => V(3),
			Self::Rook => V(5),
			Self::Queen => V(9),
			Self::King => V::INFINITY,
		}
	}

	pub const fn all() -> [Self; 6] {
		[
			Self::Pawn,
			Self::Knight,
			Self::Bishop,
			Self::Rook,
			Self::Queen,
			Self::King,
		]
	}

	pub const fn to_uppercase_fen_char(self) -> char {
		match self {
			Self::Pawn => 'P',
			Self::Knight => 'N',
			Self::Bishop => 'B',
			Self::Rook => 'R',
			Self::Queen => 'Q',
			Self::King => 'K',
		}
	}
}

impl PieceColor {
	/// This function has a very simple implementation, and it may seem
	/// unneccesary to have these 2 different types.
	/// The point is that we MAY want to add pieces that don't belong to
	/// any 1 specific player in the future, and this function makes it
	/// obvious where it is assumed that PlayerColor and PieceColor
	/// have a 1:1 correspondence.
	pub fn into_player_color(self) -> PlayerColor {
		match self {
			Self::White => PlayerColor::White,
			Self::Black => PlayerColor::Black,
		}
	}
}
