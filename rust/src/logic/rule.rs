// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use rand::Rng as _;
use rand_chacha::ChaCha12Rng;
use std::cmp::Ordering;

#[derive(Debug, Clone)]
pub struct RuleSet {
	pub vec: Vec<Rule>,
	enabled: u128,

	// how many rules there would be if you ignore the effect of those rules
	normal_count: usize,

	/// will force the next rule to be `self.forced_rules[0]`
	/// and then remove that element from this vec
	#[cfg(test)]
	pub forced_rules: Vec<Rule>,
}

impl RuleSet {
	pub fn has(&self, rule: Rule) -> bool {
		self.vec.contains(&rule)
	}

	pub fn from_parts(vec: Vec<Rule>, enabled: u128) -> Self {
		let normal_count = vec.len();
		Self {
			vec,
			enabled,
			normal_count,
			#[cfg(test)]
			forced_rules: Vec::new(),
		}
	}

	pub fn new(count: usize, rng: &mut ChaCha12Rng, enabled: u128) -> Self {
		if count + 1 > MAX_RULE_COUNT {
			panic!(
				"cannot create a ruleset with {count} rules (the maximum is {})",
				MAX_RULE_COUNT - 1
			);
		}
		if count + 1 > enabled.count_ones() as usize {
			panic!(
				"you need to have at least {} rules enabled, but you only have {} enabled",
				count + 1,
				enabled.count_ones()
			);
		}

		let mut rules = Self::from_parts(Vec::with_capacity(count), enabled);
		rules.normal_count = count;
		rules.ensure_correct_rule_count(rng);
		rules
	}

	pub fn count(&self) -> usize {
		self.vec.len()
	}

	pub fn reroll_rule(&mut self, index: usize, rng: &mut ChaCha12Rng) {
		#[cfg(test)]
		if !self.forced_rules.is_empty() {
			self.vec[index] = self.forced_rules.remove(0);
			// still advance rng
			rng.next_u64();
		}

		self.vec[index] = get_random_rule_not_in_ruleset(self, rng);
	}

	pub fn peek_next_rule(&self, rng: &ChaCha12Rng) -> Rule {
		#[cfg(test)]
		if !self.forced_rules.is_empty() {
			return self.forced_rules[0];
		}

		get_random_rule_not_in_ruleset(self, &mut rng.clone())
	}

	pub fn ensure_correct_rule_count(&mut self, rng: &mut ChaCha12Rng) {
		// there must not exist rules that will make this process not converge
		// it is up to the creator of the rules to ensure this
		for _ in 0..100 {
			match self.vec.len().cmp(&self.correct_rule_count()) {
				Ordering::Less => self.vec.push(get_random_rule_not_in_ruleset(self, rng)),
				Ordering::Equal => return,
				Ordering::Greater => _ = self.vec.pop(),
			}
		}
		panic!("ensure_correct_rule_count did not converge after 100 tries");
	}

	fn correct_rule_count(&self) -> usize {
		let mut count = self.normal_count;
		if self.has(Rule::TwoMoreRules) {
			count += 2;
		}
		count
	}

	// is used in tests
	#[allow(dead_code)]
	pub fn is_enabled(&self, rule: Rule) -> bool {
		(self.enabled >> rule.id()) & 1 == 1
	}
}

// if you add a new rule, but leave it disabled, this function must
// return the same result as before you added that rule.
// it also ensures that rng is called a consistent number of times.
// in this specific implementation, rng will always be called exactly once.
fn get_random_rule_not_in_ruleset(ruleset: &RuleSet, rng: &mut ChaCha12Rng) -> Rule {
	const {
		// since ruleset.enabled is a u128, we can enable/disable at most 128 rules
		assert!(MAX_RULE_COUNT < 128);
	}

	let mut enabled = ruleset.enabled;
	for rule in &ruleset.vec {
		enabled &= !(1 << rule.id());
	}

	if enabled == 0 {
		return Rule::Nothing;
	}

	let count = enabled.count_ones();
	let index = (rng.next_u64() % count as u64) as u16;
	let id = pos_nth_one(enabled, index);
	let rule = Rule::from_id(id).expect("all enabled rules should exist");

	debug_assert!(
		!ruleset.has(rule),
		"rolled {rule:?}, despite already being in the ruleset"
	);
	rule
}

fn pos_nth_one(mut mask: u128, mut index: u16) -> u16 {
	let mut pos = 0;
	loop {
		debug_assert!(mask != 0, "index is out of bounds");

		let ones = mask.trailing_ones() as u16;
		if index < ones {
			return pos + index;
		}
		pos += ones;
		mask >>= ones;
		index -= ones;

		let zeros = mask.trailing_zeros() as u16;
		pos += zeros;
		mask >>= zeros;
	}
}

impl RuleSet {
	pub const ALL_CURRENT_ENABLED: u128 = (1 << MAX_RULE_COUNT) - 1;

	pub const DEFAULT_CURRENT_ENABLED: u128 = Self::ALL_CURRENT_ENABLED
		& !(1 << Rule::Nothing.id())
		// these rules change gameplay very drastically, so they are disabled by default
		// you can still turn them on in the options though (once the options actually exist)
		& !(1 << Rule::TakingSwaps.id())
		& !(1 << Rule::RankMirroredTakes.id())
		& !(1 << Rule::DoubleMoves.id());
}

macro_rules! rules {
	($([$id:literal, $ident:ident, $name:literal, $desc:literal, $icon:literal $(,)?];)*) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq)]
		pub enum Rule {
			$($ident = $id,)*
		}

		const MAX_RULE_COUNT: usize = [$(Rule::$ident,)*].len();
		// const ALL_RULES: [Rule; MAX_RULE_COUNT] = [$(Rule::$ident,)*];

		impl Rule {
			pub const fn from_id(id: u16) -> Option<Self> {
				match id {
					$($id => Some(Rule::$ident),)*
					_ => None
				}
			}

			pub const fn id(self) -> u16 {
				match self {
					$(Self::$ident => $id,)*
				}
			}

			pub const fn name(self) -> &'static str {
				match self {
					$(Self::$ident => $name,)*
				}
			}

			pub const fn desc(self) -> &'static str {
				match self {
					$(Self::$ident => $desc,)*
				}
			}

			pub const fn icon(self) -> &'static str {
				match self {
					$(Self::$ident => $icon,)*
				}
			}
		}
	};
}

rules! {
	[
		0, ImmortalPawns, "Immortal Pawns",
		"Pawns cannot be killed.", "",
	];
	[
		1, BackwardsPawns, "Backwards Pawns",
		"Pawns can do their usual moves backwards.", "",
	];
	[
		2, KingCantTake, "Helpless King",
		"Kings cannot take anything.", "",
	];
	[
		3, SwapRBMoves, "Swap Rook and Bishop Moves",
		"Swaps the possible moves of rooks and bishops.", "",
	];
	[
		4, NoTakeSameValue, "No even trades",
		"You cannot take if both pieces have the same value.", "",
	];
	[
		5, EarlyPromote, "Early Promotion",
		"Pawns promote from rank 6 and onwards.", "",
	];
	[
		6, NoMoveBack, "Hold Forward",
		"No piece can move backwards.", "",
	];
	[
		7, EnPassantableStraights, "En Passant trails",
		"Straight moves leave a trail of en passant positions.", "",
	];
	[
		8, KingCastleWithAnything, "Kings Castle with anything",
		"Kings can castle with any piece and even if they already moved.", "",
	];
	[
		9, LethalTakeHigherValue, "Punching down",
		"If you take a piece with higher value, your piece dies.", "",
	];
	[
		10, LethalTakeLowerValue, "Punching up",
		"If you take a piece with lower value, your piece dies.", "",
	];
	[
		11, NoMoveWithPieceInFront, "Intimidation",
		"Pieces with another piece in front of them can't move.", "",
	];
	[
		12, BishopOneCardinal, "Slighlty cardinal Bishops",
		"Bishops can move one space cardinally.", "",
	];
	[
		13, TeleportingKnight, "Teleporting Knight",
		"Knights can teleport anywhere, but can't take.", "",
	];
	[
		14, TakingSwaps, "Taking Swaps Pieces",
		"Every direct take instead just swaps the 2 pieces involved.", "",
	];
	[
		15, MovingTogglesVisibility, "Moving toggles visibility",
		"When moving a piece it swaps between being visible and invisible.", "",
	];
	[
		16, TakingOwnPieces, "Cannibalism",
		"You can take your own pieces.", "",
	];
	[
		17, RankMirroredTakes, "Mirrored Ranks",
		"When taking, the piece on the mirrored rank will also be killed.", "",
	];
	[
		18, FileMirroredTakes, "Mirrored Files",
		"When taking, the piece on the mirrored file will also be killed.", "",
	];
	[
		19, TwoMoreRules, "Waiter, Waiter!\nMore rules please!",
		"Adds 2 more rules.", "",
	];
	[
		20, JumpingRooks, "Jumping Rooks",
		"All moves made by rooks are jumping.", "",
	];
	[
		21, JumpingBishops, "Jumping Bishops",
		"All moves made by bishops are jumping.", "",
	];
	[
		22, Nothing, "Nothing Burger",
		"Changes nothing.", "",
	];
	[
		23, LonelyCantMove, "Loneliness",
		"Pieces with no other pieces on their 8 adjacent spaces cannot move.", "",
	];
	[
		24, PawnWalkExtraMove, "Free Pawn Walks",
		"Doing a pawn walk gives you an extra move. (That one can't give you another one)", "",
	];
	[
		25, MovingLeavesBehingLink, "Afterimages",
		"When moving, you leave behind a link at the position you moved from.", "",
	];
	[
		26, MoveAtLeast3ManhattenDist, "Sprinting",
		"All moves must be at least 3 Manhatten distance long.", "",
	];
	[
		27, KingQueenSwapValue, "Royal Exchange",
		"The values of kings and queens are swapped.", "",
	];
	[
		28, OnlyMoveFromKingRectangle, "Enclosed Kingdom",
		"If there are at least 2 pieces with infinite value, you can only move pieces from inside a rectangle formed by any 2 pieces with infinite value.", "",
	];
	[
		29, OnlyMoveToPieceRectangle, "Gathering Groups",
		"When moving a piece, if there are at least 2 of its kind, you can only move it to inside a rectangle formed by any 2 of its kind.", "",
	];
	[
		30, DoubleMoves, "Double Moves",
		"You get 2 moves per turn.", "",
	];
	[
		31, PawnForwardRookTake, "Hyperspeed Pawns",
		"Pawns can take forward like a rook.", "",
	];
	[
		32, SelfExplodingTakes, "Explosive Pieces",
		"Taking a piece kills all adjacent pieces of the attackers color.", "",
	];
	[
		33, CopyMovesFromBehind, "Copycat",
		"Each piece has the moves of the piece directly behind it instead of its own. (or its regular moves)", "",
	];
	[
		34, PawnRankValueMoves, "Valuable Pawns",
		"The value of each pawn is equal to its rank and they get the moves of all piece kinds with the same value.", "",
	];
}
