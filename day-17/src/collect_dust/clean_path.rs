use path_finding::map_2d::compass::Direction;
use path_finding::map_2d::{Map, Point};

use crate::{IntersectionTile, RobotTile, Tile};

#[derive(Copy, Clone)]
pub enum Movement {
	Right,
	Left,
}

#[derive(Copy, Clone)]
pub struct MovementInstruction {
	movement: Movement,
	amount: std::num::NonZeroUsize,
}

pub fn get_clean_paths(intersections_map: &Map<IntersectionTile>) -> Vec<Vec<MovementInstruction>> {
	visit_intersections_map(intersections_map)
}

#[derive(Copy, Clone)]
enum VisitTile {
	Intersection,
	Scaffold,
	Visited,
	Empty,
}

#[derive(Copy, Clone)]
enum PositionUpdate {
	KeepMovingForward(Movement, usize),
	ChangeDirection(Movement),
}

#[derive(Copy, Clone, Debug)]
struct RobotPosition {
	direction: Direction,
	position: Point<usize>,
}

impl std::fmt::Display for Movement {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"{}",
			match self {
				Self::Right => 'R',
				Self::Left => 'L',
			}
		)
	}
}

impl std::fmt::Display for MovementInstruction {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}{}", self.movement, self.amount)
	}
}

impl From<&IntersectionTile> for VisitTile {
	fn from(intersection_tile: &IntersectionTile) -> VisitTile {
		match intersection_tile {
			IntersectionTile::IntersectionScaffold => Self::Intersection,
			IntersectionTile::Tile(tile) => match tile {
				Tile::Empty => Self::Empty,
				Tile::Scaffold => Self::Scaffold,
				Tile::Robot(_) => Self::Visited,
			},
		}
	}
}

impl std::fmt::Display for VisitTile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			f,
			"{}",
			match self {
				VisitTile::Visited => 'V',
				VisitTile::Intersection => 'O',
				VisitTile::Scaffold => '#',
				VisitTile::Empty => '.',
			}
		)
	}
}

impl VisitTile {
	fn is_visitable(&self) -> bool {
		match self {
			Self::Scaffold | Self::Intersection => true,
			Self::Visited | Self::Empty => false,
		}
	}

	fn must_be_visited(&self) -> bool {
		matches!(self, Self::Scaffold)
	}

	fn mark_visited(&mut self) {
		if matches!(self, Self::Scaffold) {
			*self = Self::Visited;
		}
	}

	fn unmark_visited(&mut self) {
		if matches!(self, Self::Visited) {
			*self = Self::Scaffold;
		}
	}
}

fn visit_intersections_map(intersections_map: &Map<IntersectionTile>) -> Vec<Vec<MovementInstruction>> {
	let mut visit_map = Map::new(
		intersections_map
			.enumerated_tiles()
			.map(|traversed_tile| VisitTile::from(traversed_tile.tile))
			.collect(),
		intersections_map.width(),
	);
	let mut robot_start =
		find_robot_start(intersections_map).expect("could not find robot start position");
	eprintln!("Robot Start: {:?}", robot_start);
	eprintln!("Map to visit.\n{}", visit_map);
	let mut cleaned_paths = Vec::new();
	visit_intersections_map_dfs(
		&mut visit_map,
		&mut robot_start,
		&mut Vec::new(),
		&mut cleaned_paths,
	);
    cleaned_paths
}

fn find_robot_start(intersections_map: &Map<IntersectionTile>) -> Option<RobotPosition> {
	intersections_map
		.enumerated_tiles()
		.find_map(|traversed_tile| {
			try_get_robot_direction_from_intersection_tile(traversed_tile.tile).map(|direction| {
				RobotPosition {
					direction,
					position: traversed_tile.position,
				}
			})
		})
}

fn is_map_fully_visited(map: &Map<VisitTile>) -> bool {
	!map.enumerated_tiles()
		.any(|traversed_tile| traversed_tile.tile.must_be_visited())
}

fn try_get_robot_direction_from_intersection_tile(
	intersection_tile: &IntersectionTile,
) -> Option<Direction> {
	match intersection_tile {
		IntersectionTile::Tile(tile) => try_get_robot_direction_from_tile(tile),
		IntersectionTile::IntersectionScaffold => None,
	}
}

fn try_get_robot_direction_from_tile(tile: &Tile) -> Option<Direction> {
	match tile {
		Tile::Robot(robot_tile) => try_get_robot_direction_from_robot_tile(robot_tile),
		Tile::Scaffold | Tile::Empty => None,
	}
}

fn try_get_robot_direction_from_robot_tile(robot_tile: &RobotTile) -> Option<Direction> {
	match robot_tile {
		RobotTile::Up => Some(Direction::North),
		RobotTile::Down => Some(Direction::South),
		RobotTile::Right => Some(Direction::East),
		RobotTile::Left => Some(Direction::West),
		RobotTile::Lost => None,
	}
}

fn visit_intersections_map_dfs(
	visit_map: &mut Map<VisitTile>,
	robot_position: &mut RobotPosition,
	current_path: &mut Vec<MovementInstruction>,
	cleaned_paths: &mut Vec<Vec<MovementInstruction>>,
) {
	if is_map_fully_visited(visit_map) {
		cleaned_paths.push(current_path.clone());
		return;
	}
	visit_intersections_map_dfs_with_position_update(
		visit_map,
		robot_position,
		current_path,
		cleaned_paths,
		PositionUpdate::ChangeDirection(Movement::Right),
	);
	visit_intersections_map_dfs_with_position_update(
		visit_map,
		robot_position,
		current_path,
		cleaned_paths,
		PositionUpdate::ChangeDirection(Movement::Left),
	);
}

fn visit_intersections_map_dfs_with_position_update(
	visit_map: &mut Map<VisitTile>,
	robot_position: &mut RobotPosition,
	current_path: &mut Vec<MovementInstruction>,
	cleaned_paths: &mut Vec<Vec<MovementInstruction>>,
	position_update: PositionUpdate,
) {
	// previous position mark
	visit_map[robot_position.position].mark_visited();

	// get previous and new directions
	let (previous_direction, previous_position) =
		(robot_position.direction, robot_position.position);
	let (movement, previous_amount, new_direction) = match position_update {
		PositionUpdate::KeepMovingForward(movement, previous_amount) => {
			(movement, previous_amount, previous_direction)
		}
		PositionUpdate::ChangeDirection(movement) => {
			(movement, 0, get_new_direction(previous_direction, movement))
		}
	};
	let mut position = previous_position;
	let mut moved_amount = previous_amount;
	// visit while possible
	while let Some(new_position) =
		get_new_visit_position_moving_in_direction(visit_map, position, new_direction)
	{
		moved_amount += 1;
		position = new_position;
		visit_map[position].mark_visited();
	}
	// if tiles were visited
	if position != previous_position {
		*robot_position = RobotPosition {
			position,
			direction: new_direction,
		};

		if matches!(visit_map[position], VisitTile::Intersection) {
			visit_intersections_map_dfs_with_position_update(
				visit_map,
				robot_position,
				current_path,
				cleaned_paths,
				PositionUpdate::KeepMovingForward(movement, moved_amount),
			);
		}

		current_path.push(MovementInstruction {
			movement,
			amount: std::num::NonZeroUsize::new(moved_amount).unwrap(),
		});
		visit_intersections_map_dfs(visit_map, robot_position, current_path, cleaned_paths);
		while position != previous_position {
			position = get_new_position_in_bounds(
				visit_map,
				position,
				get_opposite_direction(new_direction),
			)
			.unwrap();
			visit_map[position].unmark_visited();
		}
		current_path.pop();

		*robot_position = RobotPosition {
			position: previous_position,
			direction: previous_direction,
		};
	}

	// previous position unmark
	visit_map[robot_position.position].unmark_visited();
}

fn get_new_direction(previous_direction: Direction, movement: Movement) -> Direction {
	match movement {
		Movement::Right => previous_direction.right(),
		Movement::Left => previous_direction.left(),
	}
}

fn get_opposite_direction(direction: Direction) -> Direction {
	match direction {
		Direction::North => Direction::South,
		Direction::South => Direction::North,
		Direction::East => Direction::West,
		Direction::West => Direction::East,
	}
}

fn get_direction_offset(direction: Direction) -> (isize, isize) {
	match direction {
		Direction::North => (0, -1),
		Direction::South => (0, 1),
		Direction::East => (1, 0),
		Direction::West => (-1, 0),
	}
}

fn get_new_visit_position_moving_in_direction(
	visit_map: &Map<VisitTile>,
	position: Point<usize>,
	direction: Direction,
) -> Option<Point<usize>> {
	get_new_position_in_bounds(visit_map, position, direction)
		.filter(|&end| visit_map[end].is_visitable())
}

fn get_new_position_in_bounds(
	visit_map: &Map<VisitTile>,
	position: Point<usize>,
	direction: Direction,
) -> Option<Point<usize>> {
	let (offset_x, offset_y) = get_direction_offset(direction);
	let x = position.x.checked_add_signed(offset_x)?;
	let y = position.y.checked_add_signed(offset_y)?;
	Some(Point::new(x, y))
		.filter(|point| point.x < visit_map.width() && point.y < visit_map.height())
}
