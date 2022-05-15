use std::collections::{HashMap, HashSet};

use path_finding::map_2d::{Map, Point};

pub mod bitfield;
pub use bitfield::DoorsOpened;

#[derive(Debug)]
pub enum ParseTileError {
	CharacterUnknown(char),
}

impl std::fmt::Display for ParseTileError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::CharacterUnknown(character) => {
				write!(f, "character `{}` is not known", character)
			}
		}
	}
}

impl std::error::Error for ParseTileError {}

#[derive(Copy, Clone, Debug)]
pub enum Tile {
	Door(char),
	Key(char),
	Wall,
	Empty,
	Start,
}

impl std::fmt::Display for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Door(character) => write!(f, "{}", character.to_uppercase().collect::<String>()),
			Self::Key(character) => write!(f, "{}", character),
			Self::Start => write!(f, "@"),
			Self::Wall => write!(f, "#"),
			Self::Empty => write!(f, " "),
		}
	}
}

impl std::convert::TryFrom<char> for Tile {
	type Error = ParseTileError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'@' => Ok(Self::Start),
			'#' => Ok(Self::Wall),
			'.' => Ok(Self::Empty),
			_ if ('a'..='z').contains(&character) => Ok(Self::Key(character)),
			_ if ('A'..='Z').contains(&character) => Ok(Self::Door(
				character
					.to_lowercase()
					.collect::<String>()
					.chars()
					.next()
					.unwrap(),
			)),
			_ => Err(Self::Error::CharacterUnknown(character)),
		}
	}
}

#[derive(Eq, PartialEq, Hash, Copy, Clone, Debug)]
struct ShortestPathKey {
	start: Point<usize>,
	end: Point<usize>,
}

struct ShortestPathValue {
	cost: usize,
	required_doors: DoorsOpened,
}

type ShortestPaths = HashMap<ShortestPathKey, ShortestPathValue>;

struct PathDoorsOpened {
	cost: Option<usize>,
	opened_doors: DoorsOpened,
}

type PathsDoorsOpened = HashMap<ShortestPathKey, Vec<PathDoorsOpened>>;

pub struct PathsCache {
	shortest_paths: ShortestPaths,
	paths_doors_opened: PathsDoorsOpened,
}

impl PathsCache {
	pub fn get_cost(
		&self,
		from: Point<usize>,
		to: Point<usize>,
		doors_opened: DoorsOpened,
	) -> Option<usize> {
		let key = ShortestPathKey {
			start: from,
			end: to,
		};
		let swapped_key = ShortestPathKey {
			start: to,
			end: from,
		};
		let shortest_path = match self
			.shortest_paths
			.get(&key)
			.or_else(|| self.shortest_paths.get(&swapped_key))
		{
			Some(path) => path,
			None => return None,
		};
		if shortest_path.required_doors.is_empty() {
			Some(shortest_path.cost)
		} else {
			let max_doors_required = shortest_path
				.required_doors
				.get_opened_doors()
				.into_iter()
				.collect::<HashSet<char>>();
			let current_opened = max_doors_required
				.intersection(&doors_opened.get_opened_doors().into_iter().collect())
				.copied()
				.collect::<HashSet<char>>();
			self.paths_doors_opened
				.get(&key)
				.or_else(|| self.paths_doors_opened.get(&swapped_key))
				.and_then(|path_doors_opened| {
					let mut best = None;
					for pdo in path_doors_opened {
						if current_opened
							.is_superset(&pdo.opened_doors.get_opened_doors().into_iter().collect())
						{
							if best.is_none() {
								best = pdo.cost;
							} else {
								best = Some(std::cmp::min(
									best.unwrap(),
									pdo.cost.unwrap_or(usize::MAX),
								));
							}
						}
					}
					best
				})
		}
	}

	pub fn len(&self) -> usize {
		2 * (self.shortest_paths.len()
			+ self
				.paths_doors_opened
				.iter()
				.fold(0, |acc, current| acc + current.1.len()))
	}

	pub fn is_empty(&self) -> bool {
		self.shortest_paths.is_empty() && self.paths_doors_opened.is_empty()
	}
}

fn get_shortest_path_between(
	map: &Map<Tile>,
	start: &Point<usize>,
	end: &Point<usize>,
) -> Option<(ShortestPathKey, ShortestPathValue)> {
	let shortest_path = match path_finding::map_2d::shortest_path::dijkstra(
		|current_position| {
			path_finding::map_2d::neighbours::get_edge_neighbours_usize(*current_position)
				.filter(|neighbour| !matches!(map.get_tile(neighbour.x, neighbour.y), Tile::Wall))
		},
		*start,
		*end,
	) {
		Some(path) => path,
		None => return None,
	};

	let doors_required_opened =
		shortest_path
			.iter()
			.filter_map(|position| match map.get_tile(position.x, position.y) {
				Tile::Door(key) => Some(*key),
				_ => None,
			});

	let key = ShortestPathKey {
		start: *start,
		end: *end,
	};
	let value = ShortestPathValue {
		cost: shortest_path.len() - 1,
		required_doors: DoorsOpened::from_opened_doors(doors_required_opened),
	};
	Some((key, value))
}

fn get_shortest_paths(
	map: &Map<Tile>,
	key_positions: &HashMap<char, Point<usize>>,
) -> ShortestPaths {
	let mut shortest_paths = ShortestPaths::new();

	for position in key_positions.values() {
		for other_position in key_positions.values() {
			if other_position == position {
				continue;
			}
			if let Some((key, value)) = get_shortest_path_between(map, position, other_position) {
				shortest_paths.insert(key, value);
			}
		}
	}
	shortest_paths
}

fn get_shortest_paths_from_start(
	map: &Map<Tile>,
	start: &Point<usize>,
	key_positions: &HashMap<char, Point<usize>>,
) -> ShortestPaths {
	let mut result = ShortestPaths::new();
	for position in key_positions.values() {
		if let Some((key, value)) = get_shortest_path_between(map, start, position) {
			result.insert(key, value);
		}
	}
	result
}

fn complete_paths_cache_with_doors_opened_combinations(
	map: &Map<Tile>,
	shortest_paths: &ShortestPaths,
) -> PathsDoorsOpened {
	let mut paths_doors_opened = PathsDoorsOpened::new();
	for (positions, path) in shortest_paths {
		let required_doors = path.required_doors.get_opened_doors();
		if required_doors.is_empty() {
			continue;
		}

		let mut path_doors_opened = Vec::new();

		let doors_count = required_doors.len();
		for include_door_index in 0..1 << doors_count {
			let include_doors = (0..doors_count).map(|i| (include_door_index >> i) & 1 == 1);
			let new_doors_opened = include_doors.enumerate().filter_map(|(index, include)| {
				if include {
					Some(required_doors[index])
				} else {
					None
				}
			});
			let new_doors_opened = DoorsOpened::from_opened_doors(new_doors_opened);

			let new_path = path_finding::map_2d::shortest_path::dijkstra(
				|current_position| {
					path_finding::map_2d::neighbours::get_edge_neighbours_usize(*current_position)
						.filter(|neighbour| match map.get_tile(neighbour.x, neighbour.y) {
							Tile::Wall => false,
							Tile::Door(door) => new_doors_opened.is_opened(*door),
							_ => true,
						})
				},
				positions.start,
				positions.end,
			);

			path_doors_opened.push(PathDoorsOpened {
				cost: new_path.map(|path| path.len() - 1),
				opened_doors: new_doors_opened,
			});
		}

		paths_doors_opened.insert(*positions, path_doors_opened);
	}
	paths_doors_opened
}

pub fn get_keys_positions(map: &Map<Tile>) -> HashMap<char, Point<usize>> {
	(0..map.width() * map.height())
		.map(|i| (i % map.width(), i / map.width()))
		.filter_map(|(x, y)| match map.get_tile(x, y) {
			Tile::Key(key) => Some((*key, Point::new(x, y))),
			_ => None,
		})
		.collect::<HashMap<_, _>>()
}

pub fn build_path_cache(
	map: &Map<Tile>,
	start_locations: &[Point<usize>],
	key_positions: &HashMap<char, Point<usize>>,
) -> PathsCache {
	let mut shortest_paths = get_shortest_paths(map, key_positions);
	for start in start_locations {
		let extended = get_shortest_paths_from_start(map, start, key_positions);
		shortest_paths.extend(extended);
	}
	let paths_doors_opened =
		complete_paths_cache_with_doors_opened_combinations(map, &shortest_paths);
	PathsCache {
		shortest_paths,
		paths_doors_opened,
	}
}
