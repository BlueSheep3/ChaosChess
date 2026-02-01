use rand_chacha::{ChaCha12Rng, rand_core::RngCore as _};

#[derive(Debug, Clone)]
pub struct RuleSet {
	pub vec: Vec<Rule>,
}

impl RuleSet {
	pub fn has(&self, rule: Rule) -> bool {
		self.vec.contains(&rule)
	}

	pub fn from_vec(vec: Vec<Rule>) -> Self {
		Self { vec }
	}

	pub fn new(count: usize, rng: &mut ChaCha12Rng) -> Self {
		if count + 1 > MAX_RULE_COUNT {
			panic!("too many rules: cannot create a ruleset with {count} rules");
		}

		let mut rules = Self::from_vec(Vec::with_capacity(count));
		for _ in 0..count {
			let new_rule = get_random_rule_not_in_ruleset(&rules, None, rng);
			rules.vec.push(new_rule);
		}
		rules
	}

	pub fn count(&self) -> usize {
		self.vec.len()
	}

	pub fn reroll_rule(&mut self, index: usize, rng: &mut ChaCha12Rng) {
		let prev_rule = self.vec.remove(index);
		let new_rule = get_random_rule_not_in_ruleset(self, Some(prev_rule), rng);
		self.vec.insert(index, new_rule);
	}

	pub fn peek_next_rule(&self, rng: &ChaCha12Rng) -> Rule {
		get_random_rule_not_in_ruleset(self, None, &mut rng.clone())
	}
}

fn get_random_rule_not_in_ruleset(
	ruleset: &RuleSet,
	prev_rule: Option<Rule>,
	rng: &mut ChaCha12Rng,
) -> Rule {
	loop {
		let rule = get_random_rule(rng);
		if !ruleset.has(rule) && Some(rule) != prev_rule {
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
			pub const fn get_id(self) -> u16 {
				match self {
					$(Self::$ident => $id,)*
				}
			}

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
