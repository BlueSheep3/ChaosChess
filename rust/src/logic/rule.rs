use rand_chacha::{ChaCha12Rng, rand_core::RngCore as _};

#[derive(Debug, Clone)]
pub struct RuleSet {
	rules: Vec<Rule>,
}

impl RuleSet {
	pub fn is_enabled(&self, rule: Rule) -> bool {
		self.rules.contains(&rule)
	}

	pub fn new(count: usize, rng: &mut ChaCha12Rng) -> Self {
		if count + 1 > MAX_RULE_COUNT {
			panic!("too many rules: cannot create a ruleset with {count} rules");
		}

		let mut rules = Self {
			rules: Vec::with_capacity(count),
		};
		for _ in 0..count {
			let new_rule = get_random_rule_not_in_ruleset(&rules, None, rng);
			rules.rules.push(new_rule);
		}
		rules
	}

	pub fn count(&self) -> usize {
		self.rules.len()
	}

	pub fn reroll_rule(&mut self, index: usize, rng: &mut ChaCha12Rng) {
		let prev_rule = self.rules.remove(index);
		let new_rule = get_random_rule_not_in_ruleset(self, Some(prev_rule), rng);
		self.rules.insert(index, new_rule);
	}

	pub fn as_vec(&self) -> &Vec<Rule> {
		&self.rules
	}
}

fn get_random_rule_not_in_ruleset(
	ruleset: &RuleSet,
	prev_rule: Option<Rule>,
	rng: &mut ChaCha12Rng,
) -> Rule {
	loop {
		let rule = get_random_rule(rng);
		if !ruleset.is_enabled(rule) && Some(rule) != prev_rule {
			return rule;
		}
	}
}

macro_rules! rules {
	($([$id:literal, $ident:ident, $name:literal, $desc:literal, $icon:literal $(,)?];)*) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq)]
		pub enum Rule {
			$($ident,)*
		}

		const MAX_RULE_COUNT: usize = [$(Rule::$ident,)*].len();

		fn get_random_rule(rng: &mut ChaCha12Rng) -> Rule {
			let id = (rng.next_u64() % MAX_RULE_COUNT as u64) as u16;

			match id {
				$($id => Rule::$ident,)*
				_ => unreachable!("invalid rule id: {id}")
			}
		}

		impl Rule {
			pub const fn get_name(self) -> &'static str {
				match self {
					$(Self::$ident => $name,)*
				}
			}

			pub const fn get_desc(self) -> &'static str {
				match self {
					$(Self::$ident => $desc,)*
				}
			}

			pub const fn get_icon(self) -> &'static str {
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
		"Pawns cannot be killed", "",
	];
	[ // not implemented
		1, BackwardsPawns, "Backwards Pawns",
		"Pawns can do their usual moves backwards", "",
	];
	[
		2, KingCantTake, "Helpless King",
		"Kings cannot take anything", "",
	];
	[
		3, SwapRookBishopMoves, "Swap Rook and Bishop Moves",
		"Swaps the possible moves of Rooks and Bishops", "",
	];
	[
		4, NoTakeSameValue, "No even trades",
		"You cannot take if both Pieces have the same value", "",
	];
	[
		5, EarlyPromote, "Early Promotion",
		"Pawns promote from Rank 6 and onwards", "",
	];
}
