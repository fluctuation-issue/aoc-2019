use std::collections::{HashMap, HashSet};
use std::str::FromStr;

enum Direction {
	Up,
	Down,
	Right,
	Left,
}

impl Direction {
	fn moving(&self, position: &(i32, i32)) -> (i32, i32) {
		match self {
			Direction::Up => (position.0, position.1 + 1),
			Direction::Down => (position.0, position.1 - 1),
			Direction::Right => (position.0 + 1, position.1),
			Direction::Left => (position.0 - 1, position.1),
		}
	}
}

struct Movement {
	direction: Direction,
	amount: usize,
}

impl std::str::FromStr for Movement {
	type Err = &'static str;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let direction = match &string[0..1] {
			"U" => Direction::Up,
			"D" => Direction::Down,
			"R" => Direction::Right,
			"L" => Direction::Left,
			_ => return Err("direction is not recognized"),
		};
		let amount = string[1..]
			.parse::<usize>()
			.map_err(|_| "movement amount must be an integer")?;
		Ok(Self { direction, amount })
	}
}

fn parse_movements(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<Vec<Movement>>> {
	lines
		.map(|line| {
			Ok(line?
				.split(',')
				.map(Movement::from_str)
				.collect::<Result<Vec<Movement>, &'static str>>()?)
		})
		.collect()
}

fn find_intersections<M: AsRef<[Movement]>>(wire_movements: &[M]) -> Vec<((i32, i32), [usize; 2])> {
	let mut wire_points = Vec::new();
	for movements in wire_movements {
		let mut position = (0, 0);
		let mut visited = HashMap::new();
		visited.insert(position, 0);

		let mut seconds: usize = 0;
		for movement in movements.as_ref() {
			for _ in 0..movement.amount {
				position = movement.direction.moving(&position);
				seconds += 1;
				visited.entry(position).or_insert(seconds);
			}
		}
		wire_points.push(visited);
	}

	wire_points[0]
		.keys()
		.copied()
		.collect::<HashSet<(i32, i32)>>()
		.intersection(
			&wire_points[1]
				.keys()
				.copied()
				.collect::<HashSet<(i32, i32)>>(),
		)
		.map(|intersection| {
			(
				*intersection,
				[
					*wire_points[0].get(intersection).unwrap(),
					*wire_points[1].get(intersection).unwrap(),
				],
			)
		})
		.collect()
}

fn part_1<M: AsRef<[Movement]>>(wire_movements: &[M]) -> i32 {
	let intersections = find_intersections(wire_movements);
	intersections
		.into_iter()
		.map(|intersection| intersection.0)
		.filter_map(|point| {
			let result = point.0.abs() + point.1.abs();
			if result > 0 {
				Some(result)
			} else {
				None
			}
		})
		.min()
		.expect("did not find intersection")
}

fn part_2<M: AsRef<[Movement]>>(wire_movements: &[M]) -> usize {
	let intersections = find_intersections(wire_movements);
	intersections
		.into_iter()
		.filter_map(|(point, times)| {
			let distance = point.0.abs() + point.1.abs();
			let time = times[0] + times[1];
			if distance > 0 {
				Some(time)
			} else {
				None
			}
		})
		.min()
		.expect("did not find intersection")
}

fn main() -> aoc_utils::Result {
	let wire_movements = parse_movements(aoc_utils::input::read_lines()?)?;
	let closet_intersection = part_1(&wire_movements);
	println!(
		"instersection at distance: {}",
		aoc_utils::output::highlight(closet_intersection)
	);

	let combined_time = part_2(&wire_movements);
	println!(
		"better intersection requires combined time: {}",
		aoc_utils::output::highlight(combined_time)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{parse_movements, part_1, part_2};

	#[test]
	fn test_part_1_example_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(&parse_movements(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Version(1),
			159,
		)
		.expect("could not run example 1");
	}

	#[test]
	fn test_part_1_example_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(&parse_movements(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Version(2),
			135,
		)
		.expect("could not run example 2");
	}

	#[test]
	fn test_part_2_example_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(&parse_movements(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Version(1),
			610,
		)
		.expect("could not run example 1");
	}

	#[test]
	fn test_part_2_example_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(&parse_movements(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Version(2),
			410,
		)
		.expect("could not run example 2");
	}
}
