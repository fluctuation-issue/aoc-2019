use std::collections::HashMap;

#[derive(Eq, PartialEq, Debug)]
enum ParseReactionIngredientError {
	QuantityMissing,
	QuantityNull,
	NameMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseReactionIngredientError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::QuantityMissing => write!(f, "quantity is missing"),
			Self::QuantityNull => write!(f, "quantity is null"),
			Self::NameMissing => write!(f, "name is not provided"),
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseReactionIngredientError {}

#[derive(Clone, Debug)]
struct ReactionIngredient {
	name: String,
	quantity: usize,
}

impl std::fmt::Display for ReactionIngredient {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{} * {}", self.quantity, self.name)
	}
}

impl std::str::FromStr for ReactionIngredient {
	type Err = ParseReactionIngredientError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(string, " ");
		let quantity = components
			.next()
			.ok_or(Self::Err::QuantityMissing)?
			.parse::<usize>()
			.map_err(Self::Err::ParseInt)?;
		if quantity == 0 {
			Err(Self::Err::QuantityNull)
		} else {
			let name = String::from(components.next().ok_or(Self::Err::NameMissing)?);
			Ok(Self { quantity, name })
		}
	}
}

struct Reaction {
	inputs: Vec<ReactionIngredient>,
	output: ReactionIngredient,
}

impl std::fmt::Display for Reaction {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let inputs = self
			.inputs
			.iter()
			.map(|reaction| reaction.to_string())
			.collect::<Vec<String>>()
			.join(", ");
		write!(f, "{} => {}", inputs, self.output)
	}
}

#[derive(Eq, PartialEq, Debug)]
enum ParseReactionError {
	InputsMissing,
	OutputMissing,
	ParseReactionIngredient(ParseReactionIngredientError),
}

impl std::fmt::Display for ParseReactionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::InputsMissing => write!(f, "inputs are missing"),
			Self::OutputMissing => write!(f, "output is missing"),
			Self::ParseReactionIngredient(parse_reaction_ingredient_error) => write!(
				f,
				"error parsing reaction ingredient: {}",
				parse_reaction_ingredient_error
			),
		}
	}
}

impl std::error::Error for ParseReactionError {}

impl std::str::FromStr for Reaction {
	type Err = ParseReactionError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(string, "=>");
		let inputs = aoc_utils::parse::get_non_empty_splitted_trimmed(
			components.next().ok_or(Self::Err::InputsMissing)?,
			",",
		)
		.map(ReactionIngredient::from_str)
		.collect::<Result<Vec<ReactionIngredient>, ParseReactionIngredientError>>()
		.map_err(Self::Err::ParseReactionIngredient)?;
		let output =
			ReactionIngredient::from_str(components.next().ok_or(Self::Err::OutputMissing)?)
				.map_err(Self::Err::ParseReactionIngredient)?;
		Ok(Self { inputs, output })
	}
}

fn get_minimum_ore_to_produce(
	reactions: &HashMap<String, (usize, Vec<ReactionIngredient>)>,
	target: ReactionIngredient,
	reserve: &mut HashMap<String, usize>,
) -> usize {
	let in_reserve = *reserve.get(&target.name).unwrap_or(&0);
	let needed_quantity = target.quantity;
	if in_reserve >= needed_quantity {
		reserve.insert(target.name.clone(), in_reserve - needed_quantity);
		return 0;
	}
	reserve.remove(&target.name);
	let needed_quantity = needed_quantity - in_reserve;

	let (output_quantity, needed_ingredients) =
		reactions.get(&target.name).expect("no reactions found");
	let coefficient = (needed_quantity as f32 / *output_quantity as f32).ceil() as usize;
	let produced = coefficient * output_quantity;

	if produced > needed_quantity {
		assert!(!reserve.contains_key(&target.name));
		reserve.insert(target.name.clone(), produced - needed_quantity);
	}

	if needed_ingredients.len() == 1 && needed_ingredients[0].name == "ORE" {
		coefficient * needed_ingredients[0].quantity
	} else {
		needed_ingredients
			.iter()
			.map(|needed_ingredient| {
				get_minimum_ore_to_produce(
					reactions,
					ReactionIngredient {
						quantity: coefficient * needed_ingredient.quantity,
						name: needed_ingredient.name.clone(),
					},
					reserve,
				)
			})
			.sum()
	}
}

fn get_minimum_ore_to_produce_one_fuel(reactions: &[Reaction]) -> usize {
	let reactions = reactions
		.iter()
		.map(|reaction| {
			(
				reaction.output.name.clone(),
				(reaction.output.quantity, reaction.inputs.clone()),
			)
		})
		.collect::<HashMap<String, (usize, Vec<ReactionIngredient>)>>();
	let mut reserve = HashMap::new();
	get_minimum_ore_to_produce(
		&reactions,
		ReactionIngredient {
			quantity: 1,
			name: String::from("FUEL"),
		},
		&mut reserve,
	)
}

fn get_max_fuels_for_one_trillion_ore(
	reactions: &[Reaction],
	ore_required_for_one_fuel: usize,
) -> usize {
	const LIMIT: usize = 1_000_000_000_000;

	let reactions = reactions
		.iter()
		.map(|reaction| {
			(
				reaction.output.name.clone(),
				(reaction.output.quantity, reaction.inputs.clone()),
			)
		})
		.collect::<HashMap<String, (usize, Vec<ReactionIngredient>)>>();
	let start_fuels = LIMIT / ore_required_for_one_fuel;
	let mut reserve = HashMap::new();
	let mut required_ore = get_minimum_ore_to_produce(
		&reactions,
		ReactionIngredient {
			quantity: start_fuels,
			name: String::from("FUEL"),
		},
		&mut reserve,
	);
	let mut fuels = start_fuels;
	let mut min = 1;
	let mut max = fuels;
	while required_ore <= LIMIT && max - min > 1 {
		let middle = (min + max) / 2;
		let mut reserve_copy = reserve.clone();

		let ore_needed = get_minimum_ore_to_produce(
			&reactions,
			ReactionIngredient {
				quantity: middle,
				name: String::from("FUEL"),
			},
			&mut reserve_copy,
		);

		if required_ore + ore_needed <= LIMIT {
			min = 1;
			required_ore += ore_needed;
			reserve = reserve_copy;
			fuels += middle;
		} else {
			max = middle;
		}
	}
	fuels
}

fn main() -> aoc_utils::Result {
	let reactions: Vec<Reaction> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let ore_required_for_one_fuel = get_minimum_ore_to_produce_one_fuel(&reactions);
	println!(
		"ORE required: {}",
		aoc_utils::output::highlight(ore_required_for_one_fuel)
	);

	let max_fuels_for_one_trillion_ore =
		get_max_fuels_for_one_trillion_ore(&reactions, ore_required_for_one_fuel);
	println!(
		"max fuels for one trillion ore: {}",
		aoc_utils::output::highlight(max_fuels_for_one_trillion_ore)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		get_max_fuels_for_one_trillion_ore, get_minimum_ore_to_produce_one_fuel, Reaction,
	};

	#[test]
	fn test_get_minimum_ore_to_procude_one_fuel() {
		fn run_example(version: u32, expected: usize) {
			aoc_utils::test::assert_solution_from_example(
				|lines| {
					Ok(get_minimum_ore_to_produce_one_fuel(
						&aoc_utils::parse::try_load_lines(lines)?,
					))
				},
				aoc_utils::test::ExampleInputFilePath::Version(version),
				expected,
			)
			.expect(&format!("could not run part 1 for example {}", version));
		}

		run_example(1, 31);
		run_example(2, 165);
		run_example(3, 13_312);
		run_example(4, 18_0697);
		run_example(5, 2_210_736);
	}

	#[test]
	fn test_get_max_fuels_for_one_trillion_ore() {
		fn run_example(version: u32, expected: usize) {
			aoc_utils::test::assert_solution_from_example(
				|lines| {
					let reactions: Vec<Reaction> = aoc_utils::parse::try_load_lines(lines)?;
					let ore_for_one_fuel = get_minimum_ore_to_produce_one_fuel(&reactions);
					Ok(get_max_fuels_for_one_trillion_ore(
						&reactions,
						ore_for_one_fuel,
					))
				},
				aoc_utils::test::ExampleInputFilePath::Version(version),
				expected,
			)
			.expect(&format!("could not run part 2 for example {}", version));
		}

		run_example(3, 82892753);
		run_example(4, 5586022);
		run_example(5, 460664);
	}
}
