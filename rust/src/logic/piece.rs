use super::rule::RuleSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
	pub kind: PieceKind,
	pub color: PieceColor,
	pub has_moved: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
		}
	}

	pub const fn black(kind: PieceKind) -> Self {
		Self {
			kind,
			color: PieceColor::Black,
			has_moved: false,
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
}
