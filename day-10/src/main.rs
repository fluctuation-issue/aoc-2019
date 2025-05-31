use std::collections::HashMap;

const ANGLE_MULTIPLIER: f32 = 1_000_000.0;

fn parse_grid<S: AsRef<str>, I: std::iter::Iterator<Item = S>>(
	lines: I,
) -> aoc_utils::Result<(usize, usize, Vec<bool>)> {
	let mut rows = Vec::new();
	let mut width = 0;
	for line in lines {
		let line = line.as_ref();
		width = std::cmp::max(width, line.len());
		rows.push(
			line.chars()
				.map(|character| match character {
					'#' => Ok(true),
					'.' => Ok(false),
					_ => Err("unexpected character".into()),
				})
				.collect::<aoc_utils::Result<Vec<bool>>>()?,
		);
	}

	let height = rows.len();
	let mut result = vec![false; width * height];
	for (y, row) in rows.into_iter().enumerate() {
		for (x, asteroid) in row.into_iter().enumerate() {
			result[x + y * width] = asteroid;
		}
	}
	Ok((width, height, result))
}

fn parse_locations(grid: &[bool], width: usize, height: usize) -> Vec<(usize, usize)> {
	let mut locations = Vec::new();
	for y in 0..height {
		for x in 0..width {
			if grid[x + width * y] {
				locations.push((x, y));
			}
		}
	}
	locations
}

fn parse_asteroid_locations<S: AsRef<str>, I: std::iter::Iterator<Item = S>>(
	lines: I,
) -> aoc_utils::Result<Vec<(usize, usize)>> {
	let (width, height, grid) = parse_grid(lines)?;
	Ok(parse_locations(&grid, width, height))
}

fn distance(a: &(usize, usize), b: &(usize, usize)) -> usize {
	let x = if a.0 > b.0 { a.0 - b.0 } else { b.0 - a.0 };
	let y = if a.1 > b.1 { a.1 - b.1 } else { b.1 - a.1 };
	x + y
}

fn asteroid_angle(reference: (usize, usize), seen: (usize, usize)) -> i32 {
	let angle = ((reference.1 as i32 - seen.1 as i32) as f32)
		.atan2((reference.0 as i32 - seen.0 as i32) as f32);
	(angle * ANGLE_MULTIPLIER).ceil() as i32
}

fn asteroids_detected(position: (usize, usize), asteroids: &[(usize, usize)]) -> usize {
	let mut seen = HashMap::new();
	for asteroid in asteroids {
		if &position == asteroid {
			continue;
		}
		let angle = asteroid_angle(position, *asteroid);
		match seen.get(&angle) {
			None => {
				seen.insert(angle, asteroid);
			}
			Some(asteroid_in_same_line_of_sight) => {
				if distance(&position, asteroid)
					< distance(&position, asteroid_in_same_line_of_sight)
				{
					seen.insert(angle, asteroid);
				}
			}
		}
	}
	seen.len()
}

fn find_best_asteroid(locations: &[(usize, usize)]) -> ((usize, usize), usize) {
	let mut max_detected = usize::MIN;
	let mut best_location = (0, 0);
	for asteroid in locations {
		let current_detected = asteroids_detected(*asteroid, locations);
		if current_detected > max_detected {
			max_detected = current_detected;
			best_location = *asteroid;
		}
	}
	(best_location, max_detected)
}

fn map_angle_to_positive_clockwise_zero_top(angle: i32) -> i32 {
	let positive_angle = (1.5 * std::f32::consts::PI + (angle as f32 / ANGLE_MULTIPLIER))
		% (2.0 * std::f32::consts::PI);
	let mapped_angle = positive_angle;
	(mapped_angle * ANGLE_MULTIPLIER).ceil() as i32
}

fn destroy_asteroids(
	best_location: (usize, usize),
	locations: &[(usize, usize)],
) -> Vec<(usize, usize)> {
	let others_locations = locations.iter().copied().filter_map(|location| {
		if location == best_location {
			None
		} else {
			Some((
				map_angle_to_positive_clockwise_zero_top(asteroid_angle(best_location, location)),
				location,
			))
		}
	});
	let mut others_by_angle: HashMap<i32, Vec<(usize, usize)>> =
		others_locations.fold(HashMap::new(), |mut acc, current| {
			match acc.get_mut(&current.0) {
				Some(locations_for_current_angle) => locations_for_current_angle.push(current.1),
				None => {
					acc.insert(current.0, vec![current.1]);
				}
			}
			acc
		});
	for locations in others_by_angle.values_mut() {
		locations.sort_by_key(|location| distance(location, &best_location));
	}
	let mut others_by_angle: Vec<(i32, Vec<(usize, usize)>)> =
		others_by_angle.into_iter().collect();
	others_by_angle.sort_by_key(|(angle, _)| *angle);

	let mut destroyed = Vec::new();

	while !others_by_angle.is_empty() {
		for (_, locations) in others_by_angle.iter_mut() {
			destroyed.push(locations.remove(0));
		}
		others_by_angle.retain(|(_, locations)| !locations.is_empty());
	}
	destroyed
}

fn main() -> aoc_utils::Result {
	let locations = parse_asteroid_locations(aoc_utils::input::read_lines_to_vec()?.iter())?;
	let (best_location, detected) = find_best_asteroid(&locations);
	println!(
		"best location {} allow detection of {}",
		aoc_utils::output::highlight_soft(format!("{:?}", best_location)),
		aoc_utils::output::highlight(detected)
	);

	let destroyed = destroy_asteroids(best_location, &locations);
	let target = destroyed[199];
	println!(
		"200th destroyed asteroid is at location {}: {}",
		aoc_utils::output::highlight_soft(format!("{:?}", target)),
		aoc_utils::output::highlight(target.0 * 100 + target.1)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{find_best_asteroid, parse_asteroid_locations};

	fn test_find_best_asteroid_versionned_example(
		version: u32,
		location: (usize, usize),
		asteroids_detected: usize,
	) {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let locations = parse_asteroid_locations(
					lines
						.collect::<Result<Vec<String>, std::io::Error>>()?
						.iter(),
				)?;
				Ok(find_best_asteroid(&locations))
			},
			aoc_utils::test::ExampleInputFilePath::Version(version),
			(location, asteroids_detected),
		)
		.expect(&format!("could not run example {}", version));
	}

	#[test]
	fn test_find_best_asteroid_example_1() {
		test_find_best_asteroid_versionned_example(1, (3, 4), 8);
	}

	#[test]
	fn test_find_best_asteroid_example_2() {
		test_find_best_asteroid_versionned_example(2, (5, 8), 33);
	}

	#[test]
	fn test_find_best_asteroid_example_3() {
		test_find_best_asteroid_versionned_example(3, (1, 2), 35);
	}

	#[test]
	fn test_find_best_asteroid_example_4() {
		test_find_best_asteroid_versionned_example(4, (6, 3), 41);
	}

	#[test]
	fn test_find_best_asteroid_example_5() {
		test_find_best_asteroid_versionned_example(5, (11, 13), 210);
	}
}
