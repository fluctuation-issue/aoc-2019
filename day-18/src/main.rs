use std::collections::{BinaryHeap, HashMap, HashSet};

use path_finding::map_2d::{Map, Point};

use day_18::{build_path_cache, get_keys_positions, DoorsOpened, PathsCache, Tile};

#[derive(Eq, PartialEq, Hash, Clone)]
struct KeyCollectStateSeveralRobots {
	cost: usize,
	opened_doors: DoorsOpened,
	positions: Vec<Point<usize>>,
}

impl KeyCollectStateSeveralRobots {
	fn set_collected(&mut self, key: char, collected: bool) {
		self.opened_doors.set_opened(key, collected);
	}

	fn number_of_keys_to_collect(&self) -> usize {
		26 - self.opened_doors.get_opened_doors().len()
	}
}

impl std::cmp::Ord for KeyCollectStateSeveralRobots {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other.cost.cmp(&self.cost).then_with(|| {
			other
				.number_of_keys_to_collect()
				.cmp(&self.number_of_keys_to_collect())
		})
	}
}

impl std::cmp::PartialOrd for KeyCollectStateSeveralRobots {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn find_shortest_path_to_collect_all_keys_several_robots(
	key_positions: &HashMap<char, Point<usize>>,
	starts: &[Point<usize>],
	paths_cache: &PathsCache,
) -> usize {
	let all_keys = key_positions.keys().copied().collect::<HashSet<char>>();

	let mut heap = BinaryHeap::new();
	let initial_state = KeyCollectStateSeveralRobots {
		cost: 0,
		opened_doors: DoorsOpened::from_opened_doors(std::iter::empty()),
		positions: starts.iter().copied().collect(),
	};
	heap.push(initial_state);

	let mut min_cost = usize::MAX;

	let mut visited = HashSet::new();
	let mut skipped = 0;

	println!();
	while let Some(state) = heap.pop() {
		if state.cost >= min_cost {
			continue;
		}
		if state.opened_doors.get_opened_doors().len() == key_positions.len() {
			if state.cost < min_cost {
				min_cost = state.cost;
			}
			continue;
		}

		let visited_state = (state.positions.clone(), state.opened_doors.get_flag());
		if visited.contains(&visited_state) {
			skipped += 1;
			continue;
		}
		visited.insert(visited_state);

		let keys_to_collect: Vec<char> = all_keys
			.difference(&state.opened_doors.get_opened_doors().into_iter().collect())
			.copied()
			.collect();
		println!(
			"\x1b[1A\x1b[Kvisited: {} / skipped: {} / paths to check: {} / to collect: {:?}",
			visited.len(),
			skipped,
			heap.len(),
			keys_to_collect,
		);
		for (position_index, start_position) in state.positions.clone().iter().enumerate() {
			for key_to_collect in &keys_to_collect {
				let key_position = key_positions.get(key_to_collect).unwrap();

				let new_cost = match paths_cache.get_cost(
					*start_position,
					*key_position,
					state.opened_doors,
				) {
					Some(cost) => cost,
					None => continue,
				};

				let mut new_state = state.clone();
				new_state.cost += new_cost;
				new_state.set_collected(*key_to_collect, true);
				new_state.positions[position_index] = *key_position;
				if visited.contains(&(
					new_state.positions.clone(),
					new_state.opened_doors.get_flag(),
				)) {
					skipped += 1;
				} else {
					heap.push(new_state);
				}
			}
		}
	}

	min_cost
}

fn collect_all_keys(map: &Map<Tile>) -> usize {
	let start = (0..map.width() * map.height())
		.map(|i| (i % map.width(), i / map.width()))
		.find_map(|(x, y)| {
			if matches!(map.get_tile(x, y), Tile::Start) {
				Some(Point::new(x, y))
			} else {
				None
			}
		})
		.expect("start position was not provided");
	let keys_positions = get_keys_positions(map);
	let paths_cache = build_path_cache(map, &[start], &keys_positions);
	println!("cached {} paths", paths_cache.len());
	find_shortest_path_to_collect_all_keys_several_robots(&keys_positions, &[start], &paths_cache)
}

fn collect_all_keys_four_robots(mut map: Map<Tile>) -> usize {
	let start_location = (0..map.width() * map.height())
		.map(|i| (i % map.width(), i / map.width()))
		.find(|(x, y)| matches!(map.get_tile(*x, *y), Tile::Start))
		.expect("could not find start location");
	assert!(start_location.0 > 0 && start_location.1 > 0);
	map.set_tile(start_location.0, start_location.1, Tile::Wall);
	map.set_tile(start_location.0 + 1, start_location.1, Tile::Wall);
	map.set_tile(start_location.0 - 1, start_location.1, Tile::Wall);
	map.set_tile(start_location.0, start_location.1 + 1, Tile::Wall);
	map.set_tile(start_location.0, start_location.1 - 1, Tile::Wall);

	println!("{}", map);

	let start_locations = [
		Point::new(start_location.0 - 1, start_location.1 - 1),
		Point::new(start_location.0 + 1, start_location.1 - 1),
		Point::new(start_location.0 - 1, start_location.1 + 1),
		Point::new(start_location.0 + 1, start_location.1 + 1),
	];

	let keys_positions = get_keys_positions(&map);
	let paths_cache = build_path_cache(&map, &start_locations, &keys_positions);
	println!("cached paths: {}", paths_cache.len());

	find_shortest_path_to_collect_all_keys_several_robots(
		&keys_positions,
		&start_locations,
		&paths_cache,
	)
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let input = lines.join("\n");
	let map = Map::try_from_string_with_default(&input, Tile::Empty)?;

	let path_cost = collect_all_keys(&map);
	let path_cost_four_robots = collect_all_keys_four_robots(map);

	println!(
		"min path to collect all keys costs: {}",
		aoc_utils::output::highlight(path_cost)
	);
	println!(
		"min path to collect all keys costs with four robots: {}",
		aoc_utils::output::highlight(path_cost_four_robots)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{collect_all_keys, collect_all_keys_four_robots, Tile};
	use path_finding::map_2d::Map;

	fn run_collect_all_keys_example(version: u32, expected: usize) {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let input = lines.collect::<Result<Vec<String>, _>>()?.join("\n");
				let map = Map::try_from_string_with_default(&input, Tile::Empty)?;
				Ok(collect_all_keys(&map))
			},
			aoc_utils::test::ExampleInputFilePath::Version(version),
			expected,
		)
		.expect(&format!(
			"could not run collect_all_keys for example {}",
			version
		));
	}

	#[test]
	fn test_collect_all_keys() {
		run_collect_all_keys_example(1, 8);
		run_collect_all_keys_example(2, 86);
		run_collect_all_keys_example(3, 132);
		run_collect_all_keys_example(5, 81);
	}

	#[test]
	#[ignore]
	fn test_collect_all_keys_greedy() {
		run_collect_all_keys_example(4, 136);
	}

	fn run_collect_all_keys_four_robots_example(version: u32, expected: usize) {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let input = lines.collect::<Result<Vec<String>, _>>()?.join("\n");
				let map = Map::try_from_string_with_default(&input, Tile::Empty)?;
				Ok(collect_all_keys_four_robots(map))
			},
			aoc_utils::test::ExampleInputFilePath::Custom(
				format!("puzzle/example_{}_part_2.txt", version).into(),
			),
			expected,
		)
		.expect(&format!(
			"could not run collect_all_keys for example {}",
			version
		));
	}

	#[test]
	fn test_collect_all_keys_four_robots() {
		run_collect_all_keys_four_robots_example(1, 8);
		run_collect_all_keys_four_robots_example(2, 24);
		run_collect_all_keys_four_robots_example(3, 32);
		run_collect_all_keys_four_robots_example(4, 72);
	}
}
