use day_20::{donut, parse_map, recursive};

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let map = parse_map(lines)?;

	let shortest_path_cost = donut::get_shortest_path_cost(&map);
	println!(
		"shortest path through donut costs: {}",
		aoc_utils::output::highlight(shortest_path_cost)
	);

	let shortest_path_cost = recursive::get_shortest_path_cost(&map);
	println!(
		"shortest path through recursive costs: {}",
		aoc_utils::output::highlight(shortest_path_cost)
	);

	Ok(())
}
