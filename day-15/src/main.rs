use std::collections::{HashMap, HashSet};

use intcode_computer::{Computer, StackOutput};
use path_finding::map_2d::{EdgeNeighboursIndexesProvider, Point};

#[derive(Copy, Clone)]
enum Direction {
	North,
	South,
	West,
	East,
}

impl Direction {
	fn offset(&self) -> (i32, i32) {
		match self {
			Self::North => (0, 1),
			Self::South => (0, -1),
			Self::West => (-1, 0),
			Self::East => (1, 0),
		}
	}
}

impl std::convert::From<Direction> for i64 {
	fn from(direction: Direction) -> i64 {
		match direction {
			Direction::North => 1,
			Direction::South => 2,
			Direction::West => 3,
			Direction::East => 4,
		}
	}
}

#[derive(Clone)]
struct DroidInput {
	command: Direction,
}

impl std::iter::Iterator for DroidInput {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		Some(self.command.into())
	}
}

struct ShipMap {
	walls: HashSet<(i32, i32)>,
	empty_cases: HashSet<(i32, i32)>,
	oxygen_position: (i32, i32),
}

fn map_ship(program: &[i64]) -> ShipMap {
	let computer = Computer::new(
		program,
		DroidInput {
			command: Direction::North,
		},
		StackOutput::default(),
	);

	let mut walls = HashSet::new();
	let mut oxygen_position: Option<(i32, i32)> = None;

	let mut to_check = HashMap::new();
	to_check.insert((0, 0), computer);
	let mut empty_cases = HashSet::new();
	empty_cases.insert((0, 0));

	while !to_check.is_empty() {
		let droid_position = *to_check.keys().next().unwrap();
		let initial_computer = to_check.remove(&droid_position).unwrap();
		empty_cases.insert(droid_position);

		for direction in [
			Direction::North,
			Direction::South,
			Direction::East,
			Direction::West,
		] {
			let offset = direction.offset();
			let new_position = (droid_position.0 + offset.0, droid_position.1 + offset.1);
			if walls.contains(&new_position) || empty_cases.contains(&new_position) {
				continue;
			}
			let mut computer = initial_computer.clone();
			computer.input_mut().command = direction;
			while computer.output().get_outputs().is_empty() {
				computer.step();
			}
			let new_position = (droid_position.0 + offset.0, droid_position.1 + offset.1);
			let output = computer.output().get_outputs()[0];
			computer.output_mut().clear();
			match output {
				0 => {
					walls.insert(new_position);
				}
				1 => {
					if !empty_cases.contains(&new_position) && !walls.contains(&new_position) {
						to_check.insert(new_position, computer);
					}
				}
				2 => {
					oxygen_position = Some(new_position);
				}
				_ => unreachable!("droid should not output this status code"),
			}
		}
	}

	ShipMap {
		walls,
		empty_cases,
		oxygen_position: oxygen_position.expect("did not find oxygen position"),
	}
}

fn get_bounds(ship_map: &ShipMap) -> (i32, i32, i32, i32) {
	ship_map
		.walls
		.iter()
		.fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, current| {
			(
				std::cmp::min(acc.0, current.0),
				std::cmp::max(acc.1, current.0),
				std::cmp::min(acc.2, current.1),
				std::cmp::max(acc.3, current.1),
			)
		})
}

fn find_shortest_path_length_to_oxygen(ship_map: &ShipMap) -> usize {
	let (min_x, max_x, min_y, max_y) = get_bounds(ship_map);
	let oxygen_position = Point::new(
		ship_map.oxygen_position.0 - min_x,
		ship_map.oxygen_position.1 - min_y,
	);

	let shortest_path = path_finding::map_2d::shortest_path::dijkstra(
		|&position| {
			EdgeNeighboursIndexesProvider::new(position).filter(|position| {
				!ship_map
					.walls
					.contains(&(position.x as i32 + min_x, position.y as i32 + min_y))
			})
		},
		Point::new(min_x.unsigned_abs() as usize, min_y.unsigned_abs() as usize),
		Point::new(oxygen_position.x as usize, oxygen_position.y as usize),
	)
	.expect("did not find shortest path");

	for y in min_y..=max_y {
		for x in min_x..=max_x {
			let tile = if x == 0 && y == 0 {
				"S"
			} else if x == ship_map.oxygen_position.0 && y == ship_map.oxygen_position.1 {
				"O"
			} else if ship_map.walls.contains(&(x, y)) {
				"#"
			} else if shortest_path.contains(&Point::new((x - min_x) as usize, (y - min_y) as usize)) {
				"\x1b[41m \x1b[0m"
			} else {
				" "
			};
			print!("{}", tile);
		}
		println!();
	}
	println!();

	shortest_path.len() - 1
}

fn get_new_oxygen_generation(
	last_oxygen_generation: &HashSet<Point<i32>>,
	empty_cases: &HashSet<Point<i32>>,
) -> HashSet<Point<i32>> {
	let new_oxygen_generation = last_oxygen_generation
		.iter()
		.flat_map(|&position| {
            let center = Point::new(position.x as usize, position.y as usize);
            EdgeNeighboursIndexesProvider::new(center)
                .map(|point| Point::new(point.x as i32, point.y as i32))
        })
		.collect::<HashSet<_>>();
	new_oxygen_generation
		.intersection(empty_cases)
		.copied()
		.collect::<HashSet<_>>()
}

fn get_time_to_fill_with_oxygen(ship_map: &ShipMap) -> i32 {
	let mut time = 0;
	let (min_x, max_x, min_y, max_y) = get_bounds(ship_map);
	let mut empty_cases = ship_map
		.empty_cases
		.iter()
		.map(|position| Point::new(position.0 - min_x, position.1 - min_y))
		.collect::<HashSet<_>>();
	let (width, height) = (max_x - min_x + 1, max_y - min_y + 1);
	let mut last_oxygen_generation = HashSet::new();
	last_oxygen_generation.insert(Point::new(
		ship_map.oxygen_position.0 - min_x,
		ship_map.oxygen_position.1 - min_y,
	));
	let mut all_oxygens = last_oxygen_generation.clone();

	let walls = ship_map
		.walls
		.iter()
		.map(|position| Point::new(position.0 - min_x, position.1 - min_y))
		.collect::<HashSet<_>>();

	println!();
	while !empty_cases.is_empty() {
		time += 1;
		let new_oxygen_generation =
			get_new_oxygen_generation(&last_oxygen_generation, &empty_cases);
		empty_cases = empty_cases
			.difference(&new_oxygen_generation)
			.copied()
			.collect::<HashSet<_>>();
		last_oxygen_generation = new_oxygen_generation;
		all_oxygens.extend(&last_oxygen_generation);

		for y in 0..height {
			for x in 0..width {
				let point = Point::new(x, y);
				let tile = if walls.contains(&point) {
					"#"
				} else if all_oxygens.contains(&point) {
					"\x1b[44m \x1b[0m"
				} else {
					" "
				};
				print!("{}", tile);
			}
			println!();
		}

		if !empty_cases.is_empty() {
			std::thread::sleep(std::time::Duration::from_millis(5));
			println!("\x1b[{}A\x1b[J", height + 1);
		}
	}
	time
}

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;

	let ship_map = map_ship(&program);
	let shortest_path_length = find_shortest_path_length_to_oxygen(&ship_map);
	println!(
		"the shortest path to oxygen is: {}",
		aoc_utils::output::highlight(shortest_path_length)
	);

	let time_to_fill_oxygen = get_time_to_fill_with_oxygen(&ship_map);
	println!(
		"minutes to fill oxygen: {}",
		aoc_utils::output::highlight(time_to_fill_oxygen)
	);

	Ok(())
}
