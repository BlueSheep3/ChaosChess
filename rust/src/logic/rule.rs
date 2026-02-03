use rand_chacha::{ChaCha12Rng, rand_core::RngCore as _};

#[derive(Debug, Clone)]
pub struct RuleSet {
	pub vec: Vec<Rule>,
	pub enabled: u128,

	#[cfg(test)]
	/// will force the next rule to be `self.forced_rules[0]`
	/// and then remove that element from this vec
	pub forced_rules: Vec<Rule>,
}

impl RuleSet {
	pub fn has(&self, rule: Rule) -> bool {
		self.vec.contains(&rule)
	}

	pub fn from_parts(vec: Vec<Rule>, enabled: u128) -> Self {
		Self {
			vec,
			enabled,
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
		for _ in 0..count {
			let new_rule = get_random_rule_not_in_ruleset(&rules, rng);
			rules.vec.push(new_rule);
		}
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

	let count = enabled.count_ones();
	let index = (rng.next_u64() % count as u64) as u16;

	let mut id = 0;
	for _ in 0..=index {
		debug_assert!(enabled != 0);
		id += enabled.trailing_zeros() as u16;
		enabled >>= enabled.trailing_zeros();
		enabled &= !1;
	}

	let rule = Rule::from_id(id).expect("all enabled rules should exist");

	debug_assert!(
		!ruleset.has(rule),
		"rolled {rule:?}, despite already being in the ruleset"
	);
	rule
}

impl RuleSet {
	pub const ALL_CURRENT_ENABLED: u128 = (1 << MAX_RULE_COUNT) - 1;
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
}
