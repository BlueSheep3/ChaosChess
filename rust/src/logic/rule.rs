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
		if count > MAX_RULE_COUNT {
			panic!("too many rules: cannot create a ruleset with {count} rules");
		}

		let mut rules = Self {
			rules: Vec::with_capacity(count),
		};
		for _ in 0..count {
			let new_rule = get_random_rule_not_in_ruleset(&rules, rng);
			rules.rules.push(new_rule);
		}
		rules
	}

	pub fn count(&self) -> usize {
		self.rules.len()
	}

	pub fn reroll_rule(&mut self, index: usize, rng: &mut ChaCha12Rng) {
		self.rules.remove(index);
		let new_rule = get_random_rule_not_in_ruleset(self, rng);
		self.rules.insert(index, new_rule);
	}

	pub fn as_vec(&self) -> &Vec<Rule> {
		&self.rules
	}
}

fn get_random_rule_not_in_ruleset(ruleset: &RuleSet, rng: &mut ChaCha12Rng) -> Rule {
	loop {
		let rule = get_random_rule(rng);
		if !ruleset.is_enabled(rule) {
			return rule;
		}
	}
}

macro_rules! rules {
	($([$id:literal, $ident:ident, $name:literal];)*) => {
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
			pub fn get_name(self) -> &'static str {
				match self {
					$(Self::$ident => $name,)*
				}
			}
		}
	};
}

rules! {
	[0, Foo, "Foo"];
	[1, Bar, "Bar"];
	[2, Baz, "Baz"];
	[3, ImmortalPawns, "Immortal Pawns"];
	[4, BackwardsPawns, "Backwards Pawns"]; // not implemented
	[5, KingCantTake, "Kings can't take"]; // not implemented
	[6, SwapRookBishopMoves, "Swap Rook and Bishop Moves"];
	[7, NoTakeSameValue, "No even trades"];
}
