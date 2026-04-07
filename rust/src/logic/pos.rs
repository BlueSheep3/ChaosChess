// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use godot::{
	builtin::VariantType,
	meta::{FromGodot, GodotConvert, ToArg, ToGodot, conv::ByValue, shape::GodotShape},
	prelude::{ConvertError, Vector2i},
	register::info::ParamMetadata,
};
use std::{
	fmt::{self, Debug, Display},
	str::FromStr,
};

mod internals {
	use crate::logic::BOARD_LEN;
	use std::hint::assert_unchecked;

	// guaranteed to be in bounds
	#[derive(Clone, Copy, PartialEq, Eq, Hash)]
	pub struct Pos {
		x: u8,
		y: u8,
	}

	impl Pos {
		#[inline(always)]
		pub const fn x(self) -> u8 {
			// SAFETY: This expresses a guarantee that Pos has.
			// This is just here so that the compiler understand this guarantee properly.
			unsafe { assert_unchecked((self.x as usize) < BOARD_LEN) }
			self.x
		}

		#[inline(always)]
		pub const fn y(self) -> u8 {
			// SAFETY: This expresses a guarantee that Pos has.
			// This is just here so that the compiler understand this guarantee properly.
			unsafe { assert_unchecked((self.y as usize) < BOARD_LEN) }
			self.y
		}

		pub const fn from_u8(x: u8, y: u8) -> Option<Self> {
			if (x as usize) < BOARD_LEN && (y as usize) < BOARD_LEN {
				Some(Self { x, y })
			} else {
				None
			}
		}

		pub const fn from_usize(x: usize, y: usize) -> Option<Self> {
			if x < BOARD_LEN && y < BOARD_LEN {
				Some(Self {
					x: x as u8,
					y: y as u8,
				})
			} else {
				None
			}
		}

		pub const fn from_i32(x: i32, y: i32) -> Option<Self> {
			if x >= 0 && x < BOARD_LEN as i32 && y >= 0 && y < BOARD_LEN as i32 {
				Some(Self {
					x: x as u8,
					y: y as u8,
				})
			} else {
				None
			}
		}

		#[allow(dead_code)]
		pub const fn new_const<const X: u8, const Y: u8>() -> Self {
			const { assert!((X as usize) < BOARD_LEN && (Y as usize) < BOARD_LEN) }
			Self { x: X, y: Y }
		}
	}
}
pub use internals::Pos;

impl Pos {
	pub fn add(self, [ox, oy]: [i32; 2]) -> Option<Self> {
		Self::from_i32(self.x() as i32 + ox, self.y() as i32 + oy)
	}

	pub fn strict_add(self, offset: [i32; 2]) -> Self {
		match self.add(offset) {
			Some(pos) => pos,
			None => panic!("adding {offset:?} to {self} resulted in an out of bounds position"),
		}
	}

	pub fn all_unordered() -> impl Iterator<Item = Self> {
		(0..8).flat_map(|x| (0..8).map(move |y| Self::from_u8(x, y).unwrap()))
	}

	#[rustfmt::skip]
	pub fn adjacent8(self) -> Vec<Self> {
		let mut vec = Vec::new();
		for offset in [
			[-1, -1], [ 0, -1], [ 1, -1],
			[-1,  0],           [ 1,  0],
			[-1,  1], [ 0,  1], [ 1,  1],
		] {
			if let Some(pos) = self.add(offset) {
				vec.push(pos);
			}
		}
		vec
	}

	pub fn is_in_rectangle(self, a: Self, b: Self) -> bool {
		fn order(a: u8, b: u8) -> [u8; 2] {
			if a <= b { [a, b] } else { [b, a] }
		}

		let [xmin, xmax] = order(a.x(), b.x());
		let [ymin, ymax] = order(a.y(), b.y());
		(xmin..=xmax).contains(&self.x()) && (ymin..=ymax).contains(&self.y())
	}
}

impl Display for Pos {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}{}", (self.x() + b'a') as char, self.y() + 1)
	}
}
impl Debug for Pos {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		<Self as Display>::fmt(self, f)
	}
}

impl FromStr for Pos {
	// TODO better error type
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.as_bytes() {
			[a, b] => Self::from_u8(a.wrapping_sub(b'a'), b.wrapping_sub(b'1')).ok_or(()),
			_ => Err(()),
		}
	}
}

impl GodotConvert for Pos {
	type Via = Vector2i;

	fn godot_shape() -> GodotShape {
		GodotShape::Builtin {
			variant_type: VariantType::VECTOR2I,
			metadata: ParamMetadata::INT_IS_UINT8,
		}
	}
}
impl ToGodot for Pos {
	type Pass = ByValue;
	fn to_godot(&self) -> ToArg<'_, Self::Via, Self::Pass> {
		Vector2i::new(self.x() as i32, self.y() as i32)
	}
}
impl FromGodot for Pos {
	fn try_from_godot(via: Self::Via) -> Result<Self, ConvertError> {
		Self::from_i32(via.x, via.y)
			.ok_or_else(|| ConvertError::new(format!("{via:?} is not in bounds for a chess board")))
	}
}
