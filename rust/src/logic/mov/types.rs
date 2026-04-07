// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use crate::logic::pos::Pos;
use godot::{
	builtin::VariantType,
	meta::{FromGodot, GodotConvert, ToArg, ToGodot, conv::ByValue, shape::GodotShape},
	prelude::{ConvertError, Vector2i, Vector4i},
	register::info::ParamMetadata,
};
use std::{
	fmt::{self, Debug, Display},
	str::FromStr,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
	pub from: Pos,
	pub to: Pos,
}

impl Move {
	pub const fn new(from: Pos, to: Pos) -> Self {
		Self { from, to }
	}

	pub const fn delta(self) -> Vector2i {
		Vector2i::new(
			self.to.x() as i32 - self.from.x() as i32,
			self.to.y() as i32 - self.from.y() as i32,
		)
	}
}

impl Display for Move {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}{}", self.from, self.to)
	}
}

impl Debug for Move {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		<Self as Display>::fmt(self, f)
	}
}

impl FromStr for Move {
	// TODO better error type
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		if s.len() != 4 || !s.is_ascii() {
			return Err(());
		}
		let (f, t) = s.split_at(2);
		Ok(Self::new(f.parse()?, t.parse()?))
	}
}

impl GodotConvert for Move {
	type Via = Vector4i;

	fn godot_shape() -> GodotShape {
		GodotShape::Builtin {
			variant_type: VariantType::VECTOR4I,
			metadata: ParamMetadata::INT_IS_UINT8,
		}
	}
}
impl ToGodot for Move {
	type Pass = ByValue;
	fn to_godot(&self) -> ToArg<'_, Self::Via, Self::Pass> {
		let from = self.from.to_godot();
		let to = self.to.to_godot();
		Vector4i::new(from.x, from.y, to.x, to.y)
	}
}
impl FromGodot for Move {
	fn try_from_godot(via: Self::Via) -> Result<Self, ConvertError> {
		let from = Pos::try_from_godot(Vector2i::new(via.x, via.y))?;
		let to = Pos::try_from_godot(Vector2i::new(via.z, via.w))?;
		Ok(Self::new(from, to))
	}
}
