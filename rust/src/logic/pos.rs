use std::{
	fmt::{self, Debug, Display},
	str::FromStr,
};

mod internals {
	use crate::logic::BOARD_LEN;
	use std::hint::assert_unchecked;

	// guaranteed to be in bounds
	#[derive(Clone, Copy, PartialEq, Eq)]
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

		pub const fn new(x: u8, y: u8) -> Option<Self> {
			if (x as usize) < BOARD_LEN && (y as usize) < BOARD_LEN {
				Some(Self { x, y })
			} else {
				None
			}
		}

		pub const fn new_const<const X: u8, const Y: u8>() -> Self {
			const { assert!((X as usize) < BOARD_LEN && (Y as usize) < BOARD_LEN) }
			Self { x: X, y: Y }
		}
	}
}
pub use internals::Pos;

impl Pos {
	pub fn add(self, [ox, oy]: [i32; 2]) -> Option<Self> {
		let x = u8::try_from(self.x() as i32 + ox).ok()?;
		let y = u8::try_from(self.y() as i32 + oy).ok()?;
		Self::new(x, y)
	}

	pub fn strict_add(self, offset: [i32; 2]) -> Self {
		match self.add(offset) {
			Some(pos) => pos,
			None => panic!("adding {offset:?} to {self} resulted in an out of bounds position"),
		}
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
			[a, b] => Self::new(a.wrapping_sub(b'a'), b.wrapping_sub(b'1')).ok_or(()),
			_ => Err(()),
		}
	}
}
