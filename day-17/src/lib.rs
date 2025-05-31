use intcode_computer::{Computer, StackOutput};
use path_finding::map_2d::{EdgeNeighboursIndexesProvider, Map, ParseTileError, Point};

mod collect_dust;

#[derive(Copy, Clone)]
pub enum Tile {
	Scaffold,
	Empty,
	Robot(RobotTile),
}

#[derive(Copy, Clone)]
pub enum RobotTile {
	Up,
	Down,
	Right,
	Left,
	Lost,
}

#[derive(Copy, Clone)]
pub enum IntersectionTile {
	Tile(Tile),
	IntersectionScaffold,
}

pub fn retrieve_map(program: &[i64]) -> Result<Map<Tile>, ParseTileError> {
	let mut computer = Computer::new(program, std::iter::empty(), StackOutput::default());
	computer.execute();

	let map_string = computer
		.output()
		.get_outputs()
		.iter()
		.map(|value| *value as u8 as char)
		.collect::<String>();

	Map::try_from_string_with_default(&map_string, Tile::default())
}

pub fn find_intersections_map(map: &Map<Tile>) -> Map<IntersectionTile> {
	fn is_intersection(map: &Map<Tile>, point: Point<usize>) -> bool {
		let are_neighbours_scaffhold = map
			.make_checked_indexes_provider(EdgeNeighboursIndexesProvider::new(point))
			.all(|neighbour| matches!(map[neighbour], Tile::Scaffold));
		matches!(map[point], Tile::Scaffold) && are_neighbours_scaffhold
	}
	let intersection_tiles = map
		.enumerated_tiles()
		.map(|traversed_tile| {
			if is_intersection(map, traversed_tile.position) {
				IntersectionTile::IntersectionScaffold
			} else {
				IntersectionTile::Tile(*traversed_tile.tile)
			}
		})
		.collect::<Vec<_>>();
	Map::new(intersection_tiles, map.width())
}

pub fn get_intersection_values_sum(map: &Map<IntersectionTile>) -> usize {
	map.enumerated_tiles()
		.map(|traversed_tile| {
			if matches!(traversed_tile.tile, IntersectionTile::IntersectionScaffold) {
				traversed_tile.position.x * traversed_tile.position.y
			} else {
				0
			}
		})
		.sum::<usize>()
}

pub fn clean_scaffold(program: &[i64]) -> i64 {
	collect_dust::clean_scaffold(
		program,
		"A,B,A,B,C,A,C,A,C,B",
		["R,12,L,8,L,4,L,4", "L,8,R,6,L,6", "L,8,L,4,R,12,L,6,L,4"],
	)
}

impl std::fmt::Display for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", char::from(self))
	}
}

impl Default for Tile {
	fn default() -> Self {
		Self::Empty
	}
}

impl From<&Tile> for char {
	fn from(tile: &Tile) -> char {
		match tile {
			Tile::Empty => '.',
			Tile::Scaffold => '#',
			Tile::Robot(robot_tile) => char::from(robot_tile),
		}
	}
}

impl TryFrom<char> for Tile {
	type Error = ParseTileError;
	fn try_from(letter: char) -> Result<Self, Self::Error> {
		match letter {
			'.' => Ok(Self::Empty),
			'#' => Ok(Self::Scaffold),
			_ => Ok(Self::Robot(RobotTile::try_from(letter)?)),
		}
	}
}

impl From<&RobotTile> for char {
	fn from(robot_tile: &RobotTile) -> char {
		match robot_tile {
			RobotTile::Up => '^',
			RobotTile::Down => 'v',
			RobotTile::Right => '>',
			RobotTile::Left => '<',
			RobotTile::Lost => 'X',
		}
	}
}

impl TryFrom<char> for RobotTile {
	type Error = ParseTileError;
	fn try_from(letter: char) -> Result<Self, Self::Error> {
		match letter {
			'^' => Ok(Self::Up),
			'v' => Ok(Self::Down),
			'>' => Ok(Self::Right),
			'<' => Ok(Self::Left),
			'X' => Ok(Self::Lost),
			_ => Err(ParseTileError::UnknownTileCharacter(letter)),
		}
	}
}

impl std::fmt::Display for IntersectionTile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", char::from(self))
	}
}

impl From<&IntersectionTile> for char {
	fn from(intersection_tile: &IntersectionTile) -> char {
		match intersection_tile {
			IntersectionTile::IntersectionScaffold => 'O',
			IntersectionTile::Tile(tile) => char::from(tile),
		}
	}
}
