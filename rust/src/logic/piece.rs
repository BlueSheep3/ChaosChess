use super::{PlayerColor, rule::RuleSet};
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
pub enum PieceValue {
	Nat(u32),
	Infinity,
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

	pub fn get_value(self, _rules: &RuleSet) -> PieceValue {
		match self.kind {
			PieceKind::Pawn => PieceValue::Nat(1),
			PieceKind::Knight => PieceValue::Nat(3),
			PieceKind::Bishop => PieceValue::Nat(3),
			PieceKind::Rook => PieceValue::Nat(5),
			PieceKind::Queen => PieceValue::Nat(9),
			PieceKind::King => PieceValue::Infinity,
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
	// This function has a very simple implementation, and it may seem
	// unneccesary to have these 2 different types.
	// The point is that we MAY want to add pieces that don't belong to
	// any 1 specific player in the future, and this function makes it
	// obvious where it is assumed that PlayerColor and PieceColor
	// have a 1:1 correspondence.
	pub fn into_player_color(self) -> PlayerColor {
		match self {
			Self::White => PlayerColor::White,
			Self::Black => PlayerColor::Black,
		}
	}
}
