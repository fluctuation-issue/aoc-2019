use aoc_utils::parse::ParseWordError;

#[derive(Debug)]
enum ShuffleTechnique {
	Deal { increment: u32 },
	Cut { n: i32 },
	DealNew,
}

#[derive(Debug)]
enum ParseShuffleTechniqueError {
	TechniqueMissing,
	TechniqueInvalid(String),
	CutNumberMissing,
	IncrementMissing,
	ParseInt(std::num::ParseIntError),
	ParseWord(ParseWordError),
}

impl std::fmt::Display for ParseShuffleTechniqueError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::TechniqueMissing => write!(f, "technique name is missing"),
			Self::TechniqueInvalid(technique_name) => {
				write!(f, "technique `{}` is invalid", technique_name)
			}
			Self::CutNumberMissing => write!(f, "cut number is missing"),
			Self::IncrementMissing => write!(f, "increment is missing"),
			Self::ParseInt(parse_int_error) => {
				write!(f, "error parsing integer: {}", parse_int_error)
			}
			Self::ParseWord(parse_word_error) => {
				write!(f, "error parsing word: {}", parse_word_error)
			}
		}
	}
}

impl std::error::Error for ParseShuffleTechniqueError {}

impl std::str::FromStr for ShuffleTechnique {
	type Err = ParseShuffleTechniqueError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut words = string.split_whitespace();
		let first_word = words.next().ok_or(Self::Err::TechniqueMissing)?;
		match first_word {
			"cut" => {
				let n = words
					.next()
					.ok_or(Self::Err::CutNumberMissing)?
					.parse::<i32>()
					.map_err(Self::Err::ParseInt)?;
				Ok(Self::Cut { n })
			}
			"deal" => {
				let mut words = words.peekable();
				if aoc_utils::parse::match_exact_word("with", words.peek()).is_ok() {
					aoc_utils::parse::try_parse_exact_word("with", &mut words)
						.map_err(Self::Err::ParseWord)?;
					aoc_utils::parse::try_parse_exact_word("increment", &mut words)
						.map_err(Self::Err::ParseWord)?;
					let increment = words
						.next()
						.ok_or(Self::Err::IncrementMissing)?
						.parse::<u32>()
						.map_err(Self::Err::ParseInt)?;
					Ok(Self::Deal { increment })
				} else {
					aoc_utils::parse::try_parse_exact_word("into", &mut words)
						.map_err(Self::Err::ParseWord)?;
					aoc_utils::parse::try_parse_exact_word("new", &mut words)
						.map_err(Self::Err::ParseWord)?;
					aoc_utils::parse::try_parse_exact_word("stack", &mut words)
						.map_err(Self::Err::ParseWord)?;
					Ok(Self::DealNew)
				}
			}
			_ => Err(Self::Err::TechniqueInvalid(String::from(first_word))),
		}
	}
}

struct CardsDeck {
	cards: Vec<u32>,
}

impl CardsDeck {
	fn new(n: usize) -> Self {
		Self {
			cards: (0..n as u32).collect(),
		}
	}

	fn deal_new(&mut self) {
		let cards_len = self.cards.len();
		for i in 0..cards_len / 2 {
			self.cards.swap(i, cards_len - i - 1);
		}
	}

	fn deal(&mut self, increment: u32) {
		let mut buffer = self.cards[1..].iter().copied().collect::<Vec<_>>();
		let mut position = 0;
		while !buffer.is_empty() {
			position += increment as usize;
			position %= self.cards.len();
			self.cards[position] = buffer.remove(0);
		}
	}

	fn cut(&mut self, n: i32) {
		if n > 0 {
			self.cards.extend_from_within(0..n as usize);
			self.cards.drain(0..n as usize);
		} else {
			let n = -n as usize;
			let removed = self.cards.drain(..self.cards.len() - n).collect::<Vec<_>>();
			self.cards.extend(removed);
		}
	}
}

fn apply_shuffle_techniques(techniques: &[ShuffleTechnique], target: &mut CardsDeck) {
	for technique in techniques {
		match technique {
			ShuffleTechnique::Cut { n } => target.cut(*n),
			ShuffleTechnique::DealNew => target.deal_new(),
			ShuffleTechnique::Deal { increment } => target.deal(*increment),
		}
	}
}

fn follow_card_position_applying_shuffle_techniques(
	techniques: &[ShuffleTechnique],
	number_of_cards: usize,
	start_position: usize,
) -> usize {
	let mut position = start_position;
	for technique in techniques {
		let new_position = match technique {
			ShuffleTechnique::DealNew => number_of_cards - position - 1,
			ShuffleTechnique::Deal { increment } => {
				(*increment as usize * position) % number_of_cards
			}
			ShuffleTechnique::Cut { n } => match n {
				0 => position,
				_ if *n > 0 => (position + number_of_cards - *n as usize) % number_of_cards,
				_ => (position + (-*n as usize)) % number_of_cards,
			},
		};

		position = new_position;
	}
	position
}

fn follow_card_position_repeating_shuffle_techniques(
	techniques: &[ShuffleTechnique],
	times: usize,
	number_of_cards: usize,
	start_position: usize,
) -> usize {
	let mut position = start_position;
	for _ in 0..times {
		position =
			follow_card_position_applying_shuffle_techniques(techniques, number_of_cards, position)
	}
	position
}

fn reverse_cut(number_of_cards: i128, position: i128, n: i128) -> i128 {
	assert!(position > -1);
	(position + n + number_of_cards) % number_of_cards
}

fn reverse_deal_new(number_of_cards: i128, position: i128) -> i128 {
	assert!(position > -1);
	number_of_cards - position - 1
}

fn reverse_deal_increment(number_of_cards: i128, position: i128, increment: i128) -> i128 {
	assert!(position > -1);
	(modinv(increment, number_of_cards).unwrap() * position) % number_of_cards
}

fn reverse_shuffles_once(
	techniques: &[ShuffleTechnique],
	number_of_cards: i128,
	start_position: i128,
) -> i128 {
	let mut result = start_position;
	for technique in techniques.iter().rev() {
		result = match technique {
			ShuffleTechnique::Cut { n } => reverse_cut(number_of_cards, result, *n as i128),
			ShuffleTechnique::Deal { increment } => {
				reverse_deal_increment(number_of_cards, result, *increment as i128)
			}
			ShuffleTechnique::DealNew => reverse_deal_new(number_of_cards, result),
		};
	}
	result
}

fn reverse_shuffles(
	techniques: &[ShuffleTechnique],
	times: usize,
	number_of_cards: usize,
	start_position: usize,
) -> usize {
	let number_of_cards = number_of_cards as i128;
	// y = ax + b
	// z = ay + b
	// y - z = ax + b - ay + b = ax - ay = a (x - y)
	// a = (y - z) / (x - y)
	let x = start_position as i128;
	let y = reverse_shuffles_once(techniques, number_of_cards, x);
	let z = reverse_shuffles_once(techniques, number_of_cards, y);

	let a = ((y - z) * modinv(x - y + number_of_cards, number_of_cards).unwrap()) % number_of_cards;
	let b = (y - a * x) % number_of_cards;

	let expmod_a_times_number_of_cards = expmod(a, times as i128, number_of_cards);
	let intermediate = ((expmod_a_times_number_of_cards - 1)
		* modinv(a - 1, number_of_cards).unwrap())
		% number_of_cards;
	let intermediate = ((intermediate * b) % number_of_cards) + number_of_cards % number_of_cards;

	((expmod_a_times_number_of_cards * x + intermediate) % number_of_cards) as usize
}

fn expmod(base: i128, mut exponent: i128, modulus: i128) -> i128 {
	let mut result = 1;
	let mut base = base % modulus;
	while exponent > 0 {
		if exponent % 2 == 1 {
			result = (result * base) % modulus;
		}
		exponent /= 2;
		base = (base * base) % modulus;
	}
	result
}

fn modinv(a: i128, m: i128) -> Option<i128> {
	let (g, x, _) = extended_euclidean_algorithm(a, m);
	if g != 1 {
		None
	} else {
		let r = ((x % m) + m) % m;
		assert_eq!((a * r) % m, 1);
		Some(r)
	}
}

fn update_step(a: &mut i128, old_a: &mut i128, quotient: i128) {
	let temp = *a;
	*a = *old_a - quotient * temp;
	*old_a = temp;
}

pub fn extended_euclidean_algorithm(a: i128, b: i128) -> (i128, i128, i128) {
	let (mut old_r, mut rem) = (a, b);
	let (mut old_s, mut coeff_s) = (1, 0);
	let (mut old_t, mut coeff_t) = (0, 1);

	while rem != 0 {
		let quotient = old_r / rem;

		update_step(&mut rem, &mut old_r, quotient);
		update_step(&mut coeff_s, &mut old_s, quotient);
		update_step(&mut coeff_t, &mut old_t, quotient);
	}

	(old_r, old_s, old_t)
}

fn main() -> aoc_utils::Result {
	let shuffle_techniques: Vec<ShuffleTechnique> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let mut deck = CardsDeck::new(10_007);
	apply_shuffle_techniques(&shuffle_techniques, &mut deck);

	let position = deck
		.cards
		.iter()
		.position(|card| *card == 2019)
		.ok_or("could not find card 2019")?;
	assert_eq!(
		position,
		follow_card_position_repeating_shuffle_techniques(&shuffle_techniques, 1, 10_007, 2019,)
	);
	println!(
		"card \x1b[33m2019\x1b[0m is at position: {}",
		aoc_utils::output::highlight(position)
	);

	let reversed_position =
		reverse_shuffles(&shuffle_techniques, 101741582076661, 119315717514047, 2020);
	println!(
		"card that ended at position \x1b[33m2020\x1b[0m: {}",
		aoc_utils::output::highlight(reversed_position)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{apply_shuffle_techniques, CardsDeck, ShuffleTechnique};

	#[test]
	fn test_new_cards_deck() {
		let deck = CardsDeck::new(8);
		assert_eq!(deck.cards, vec![0, 1, 2, 3, 4, 5, 6, 7]);
	}

	#[test]
	fn test_cards_deck_deal_new_even() {
		let mut deck = CardsDeck {
			cards: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
		};
		deck.deal_new();
		assert_eq!(deck.cards, vec![9, 8, 7, 6, 5, 4, 3, 2, 1, 0]);
	}

	#[test]
	fn test_cards_deck_deal_new_odd() {
		let mut deck = CardsDeck {
			cards: vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
		};
		deck.deal_new();
		assert_eq!(deck.cards, vec![8, 7, 6, 5, 4, 3, 2, 1, 0]);
	}

	#[test]
	fn test_cards_deck_cut_positive() {
		let mut deck = CardsDeck {
			cards: vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
		};
		deck.cut(0);
		assert_eq!(deck.cards, vec![0, 1, 2, 3, 4, 5, 6, 7, 8]);
		deck.cut(3);
		assert_eq!(deck.cards, vec![3, 4, 5, 6, 7, 8, 0, 1, 2]);
	}

	#[test]
	fn test_cards_deck_cut_negative() {
		let mut deck = CardsDeck {
			cards: vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
		};
		deck.cut(-3);
		assert_eq!(deck.cards, vec![6, 7, 8, 0, 1, 2, 3, 4, 5]);
	}

	#[test]
	fn test_cards_deck_deal() {
		let mut deck = CardsDeck {
			cards: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
		};
		deck.deal(3);
		assert_eq!(deck.cards, vec![0, 7, 4, 1, 8, 5, 2, 9, 6, 3]);
	}

	fn test_apply_shuffle_techniques_example(version: u32, expected: &[u32]) {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let shuffle_techniques: Vec<ShuffleTechnique> =
					aoc_utils::parse::try_load_lines(lines)?;
				let mut deck = CardsDeck::new(10);
				apply_shuffle_techniques(&shuffle_techniques, &mut deck);
				Ok(deck.cards)
			},
			aoc_utils::test::ExampleInputFilePath::Version(version),
			expected.iter().copied().collect(),
		)
		.expect(&format!("could not run example {}", version));
	}

	#[test]
	fn test_apply_shuffle_techniques_example_1() {
		test_apply_shuffle_techniques_example(1, &[0, 3, 6, 9, 2, 5, 8, 1, 4, 7]);
	}

	#[test]
	fn test_apply_shuffle_techniques_example_2() {
		test_apply_shuffle_techniques_example(2, &[3, 0, 7, 4, 1, 8, 5, 2, 9, 6]);
	}

	#[test]
	fn test_apply_shuffle_techniques_example_3() {
		test_apply_shuffle_techniques_example(3, &[6, 3, 0, 7, 4, 1, 8, 5, 2, 9]);
	}

	#[test]
	fn test_apply_shuffle_techniques_example_4() {
		test_apply_shuffle_techniques_example(4, &[9, 2, 5, 8, 1, 4, 7, 0, 3, 6]);
	}
}
