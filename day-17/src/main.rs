use day_17::{
	clean_scaffold, find_intersections, get_intersection_values_sum, print_map_with_intersections,
	retrieve_map,
};

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;
	let (width, height, tiles) = retrieve_map(&program);

	let intersections = find_intersections(&tiles, width, height);
	let _ = print_map_with_intersections(std::io::stderr(), width, height, &tiles, &intersections);
	let intersection_values_sum = get_intersection_values_sum(&intersections);
	println!(
		"sum of intersection values: {}",
		aoc_utils::output::highlight(intersection_values_sum)
	);

	let collected_dust = clean_scaffold(
		&program,
		"A,B,A,B,C,A,C,A,C,B",
		["R,12,L,8,L,4,L,4", "L,8,R,6,L,6", "L,8,L,4,R,12,L,6,L,4"],
	);
	println!(
		"collected dust: {}",
		aoc_utils::output::highlight(collected_dust)
	);

	Ok(())
}
