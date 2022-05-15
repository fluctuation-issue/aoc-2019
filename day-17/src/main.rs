use std::collections::HashSet;

use intcode_computer::{Computer, StackOutput};

#[derive(Copy, Clone)]
enum Tile {
	Scaffold,
	Empty,
}

fn parse_map(string: &str) -> (usize, usize, Vec<Tile>) {
	let mut width = 0;
	let mut rows = Vec::new();
	for line in string.split('\n') {
		width = std::cmp::max(width, line.len());
		rows.push(
			line.chars()
				.filter_map(|character| match character {
					'.' => Some(Tile::Empty),
					'#' => Some(Tile::Scaffold),
					'^' | '<' | '>' | 'v' => Some(Tile::Scaffold),
					_ => None,
				})
				.collect::<Vec<Tile>>(),
		);
	}

	let height = rows.len();
	let mut tiles = vec![Tile::Empty; width * height];
	for (y, row) in rows.into_iter().enumerate() {
		for (x, tile) in row.into_iter().enumerate() {
			tiles[x + y * width] = tile;
		}
	}
	(width, height, tiles)
}

fn find_intersections(tiles: &[Tile], width: usize, height: usize) -> HashSet<(usize, usize)> {
	let mut result = HashSet::new();
	for y in 1..height - 1 {
		for x in 1..width - 1 {
			let coordinates = [(x, y), (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];

			let is_intersection = coordinates
				.into_iter()
				.all(|position| matches!(tiles[position.0 + position.1 * width], Tile::Scaffold));
			if is_intersection {
				result.insert((x, y));
			}
		}
	}
	result
}

fn retrieve_map(program: &[i64]) -> (usize, usize, Vec<Tile>) {
	let mut computer = Computer::new(program, std::iter::empty(), StackOutput::default());
	computer.execute();

	let mut map_string = String::new();
	for value in computer
		.output()
		.get_outputs()
		.iter()
		.map(|value| *value as u8 as char)
	{
		map_string.push(value);
	}

	parse_map(&map_string)
}

fn print_map_with_intersections(
	width: usize,
	height: usize,
	tiles: &[Tile],
	intersections: &HashSet<(usize, usize)>,
) {
	for y in 0..height {
		for x in 0..width {
			let output = if intersections.contains(&(x, y)) {
				'O'
			} else {
				match tiles[x + y * width] {
					Tile::Empty => '.',
					Tile::Scaffold => '#',
				}
			};
			print!("{}", output);
		}
		println!();
	}
}

fn get_intersection_values_sum(intersections: &HashSet<(usize, usize)>) -> usize {
	intersections
		.iter()
		.map(|position| position.0 * position.1)
		.sum::<usize>()
}

struct AsciiInput<'a> {
	input: &'a str,
	index: usize,
}

impl<'a> std::iter::Iterator for AsciiInput<'a> {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		if self.index + 1 > self.input.len() {
			None
		} else {
			let character = self.input.chars().nth(self.index).unwrap();
			self.index += 1;
			Some(character as u8 as i64)
		}
	}
}

fn clean_scaffold(program: &[i64], main_routine: &str, movement_functions: [&str; 3]) -> i64 {
	let input_instructions = format!(
		"{}\n{}\n{}\n{}\nn\n",
		main_routine, movement_functions[0], movement_functions[1], movement_functions[2]
	);
	let mut computer = Computer::new(
		program,
		AsciiInput {
			input: &input_instructions,
			index: 0,
		},
		StackOutput::default(),
	);
	computer.write_memory(0, 2);
	computer.execute();
	*computer.output().get_outputs().last().unwrap()
}

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;
	let (width, height, tiles) = retrieve_map(&program);

	let intersections = find_intersections(&tiles, width, height);
	print_map_with_intersections(width, height, &tiles, &intersections);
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
