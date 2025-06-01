use std::collections::HashMap;

use path_finding::map_2d::{EdgeNeighboursIndexesProvider, Point};

pub mod donut;
pub mod recursive;

#[derive(Clone)]
enum Tile {
	Wall,
	OpenPassage,
	Void,
	Portal(char),
}

pub struct Map {
	width: usize,
	height: usize,
	tiles: Vec<Tile>,
	gates: HashMap<Point<usize>, Point<usize>>,
	pub start: Point<usize>,
	pub end: Point<usize>,
}

impl std::fmt::Display for Map {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			for x in 0..self.width {
				write!(
					f,
					"{}",
					match self.tiles[x + y * self.width] {
						Tile::Wall => String::from("#"),
						Tile::Void => String::from(" "),
						Tile::OpenPassage => String::from("."),
						Tile::Portal(character) => {
							let current_point = Point::new(x, y);
							if self.gates.contains_key(&current_point) {
								format!("\x1b[31m{}\x1b[0m", character)
							} else if self.start == current_point {
								format!("\x1b[32m{}\x1b[0m", character)
							} else if self.end == current_point {
								format!("\x1b[33m{}\x1b[0m", character)
							} else {
								format!("{}", character)
							}
						}
					}
				)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

impl Map {
	fn find_other_portal(&self, entrance: Point<usize>) -> Option<Point<usize>> {
		self.gates.get(&entrance).copied()
	}
}

fn load_tiles(lines: aoc_utils::input::Lines) -> aoc_utils::Result<(usize, usize, Vec<Tile>)> {
	let mut rows = Vec::new();
	let mut width = 0;
	for line in lines {
		let line = line?;
		width = std::cmp::max(width, line.len());

		let row = line
			.chars()
			.map(|character| match character {
				' ' => Tile::Void,
				'.' => Tile::OpenPassage,
				'#' => Tile::Wall,
				_ => Tile::Portal(character),
			})
			.collect::<Vec<Tile>>();
		rows.push(row);
	}

	let height = rows.len();
	let mut tiles = vec![Tile::Void; width * height];
	for (y, row) in rows.into_iter().enumerate() {
		for (x, tile) in row.into_iter().enumerate() {
			tiles[x + y * width] = tile;
		}
	}
	Ok((width, height, tiles))
}

struct LoadedGates {
	gates: HashMap<Point<usize>, Point<usize>>,
	start: Point<usize>,
	end: Point<usize>,
}

fn load_gates(width: usize, height: usize, tiles: &[Tile]) -> LoadedGates {
	let mut start = None;
	let mut end = None;
	let mut gates = HashMap::<
		String,
		(
			Option<(Point<usize>, Point<usize>)>,
			Option<(Point<usize>, Point<usize>)>,
		),
	>::new();
	let mut gate_positions = (0..width * height)
		.filter_map(|i| {
			let x = i % width;
			let y = i / width;
			match &tiles[x + y * width] {
				Tile::Portal(portal) => Some((*portal, Point::new(x, y))),
				_ => None,
			}
		})
		.collect::<Vec<_>>();
	let mut gate_pairs = Vec::new();
	while !gate_positions.is_empty() {
		let first = gate_positions.remove(0);
		let matching_position = gate_positions
			.iter()
			.position(|point| first.1.taxicab_distance_to(&point.1) == 1)
			.unwrap();
		let second = gate_positions.remove(matching_position);
		gate_pairs.push((first, second));
	}
	for pair in gate_pairs {
		let portal_name = if pair.0 .1.x == pair.1 .1.x {
			// from top to bottom
			if pair.0 .1.y < pair.1 .1.y {
				format!("{}{}", pair.0 .0, pair.1 .0)
			} else {
				format!("{}{}", pair.1 .0, pair.0 .0)
			}
		} else {
			// from right to left
			if pair.0 .1.x < pair.1 .1.x {
				format!("{}{}", pair.0 .0, pair.1 .0)
			} else {
				format!("{}{}", pair.1 .0, pair.0 .0)
			}
		};
		let (portal_entrance, portal_exit) = EdgeNeighboursIndexesProvider::new(pair.0 .1)
			.find_map(|position| {
				if matches!(tiles[position.x + position.y * width], Tile::OpenPassage) {
					Some((pair.0 .1, position))
				} else {
					None
				}
			})
			.or_else(|| {
				EdgeNeighboursIndexesProvider::new(pair.1 .1).find_map(|position| {
					if matches!(tiles[position.x + position.y * width], Tile::OpenPassage) {
						Some((pair.1 .1, position))
					} else {
						None
					}
				})
			})
			.unwrap();

		match portal_name.as_str() {
			"AA" => {
				start = Some(portal_exit);
			}
			"ZZ" => {
				end = Some(portal_exit);
			}
			_ => match gates.get_mut(&portal_name) {
				Some(pair) => {
					assert!(pair.1.is_none());
					pair.1 = Some((portal_entrance, portal_exit));
				}
				None => {
					gates.insert(portal_name, (Some((portal_entrance, portal_exit)), None));
				}
			},
		}
	}

	let gates = gates
		.values()
		.flat_map(|(a, b)| {
			let ((entrance_a, exit_a), (entrance_b, exit_b)) =
				a.zip(*b).expect("could not connect gates");
			vec![(entrance_a, exit_b), (entrance_b, exit_a)]
		})
		.collect::<HashMap<_, _>>();

	LoadedGates {
		gates,
		start: start.expect("did not find entrance"),
		end: end.expect("did not find exit"),
	}
}

pub fn parse_map(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Map> {
	let (width, height, tiles) = load_tiles(lines)?;
	let loaded_gates = load_gates(width, height, &tiles);

	Ok(Map {
		width,
		height,
		tiles,
		gates: loaded_gates.gates,
		start: loaded_gates.start,
		end: loaded_gates.end,
	})
}
