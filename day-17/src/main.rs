use day_17::{clean_scaffold, find_intersections_map, get_intersection_values_sum, retrieve_map};

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;

	part_1(&program)?;
	part_2(&program)?;

	Ok(())
}

fn part_1(program: &[i64]) -> aoc_utils::Result<()> {
	let map = retrieve_map(program)?;

	let intersections_map = find_intersections_map(&map);
	eprintln!("{}", intersections_map);
	let intersection_values_sum = get_intersection_values_sum(&intersections_map);
	println!(
		"sum of intersection values: {}",
		aoc_utils::output::highlight(intersection_values_sum)
	);

	Ok(())
}

fn part_2(program: &[i64]) -> aoc_utils::Result<()> {
	let collected_dust = clean_scaffold(program)?;
	println!(
		"collected dust: {}",
		aoc_utils::output::highlight(collected_dust)
	);
	Ok(())
}
