use path_finding::map_2d::{EdgeNeighboursIndexesProvider, Point};

use super::{Map, Tile};

#[derive(Eq, PartialEq, Clone, Hash)]
struct State {
	path: Vec<Point<usize>>,
	recursion_level: usize,
}

impl State {
	fn cost(&self) -> usize {
		self.path.len() - 1
	}

	fn position(&self) -> Point<usize> {
		*self.path.last().unwrap()
	}
}

impl std::cmp::Ord for State {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other
			.recursion_level
			.cmp(&self.recursion_level)
			.then_with(|| other.cost().cmp(&self.cost()))
	}
}

impl std::cmp::PartialOrd for State {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

fn get_shortest_path(map: &Map) -> Option<Vec<Point<usize>>> {
	use std::collections::{BinaryHeap, HashSet};
	let mut heap = BinaryHeap::new();
	let initial_state = State {
		path: vec![map.start],
		recursion_level: 0,
	};
	heap.push(initial_state);

	let mut min_path = None;
	let mut min_cost = usize::MAX;

	let mut visited = HashSet::new();
	println!();
	while let Some(state) = heap.pop() {
		if state.position() == map.end {
			if state.recursion_level == 0 && state.cost() < min_cost {
				min_cost = state.cost();
				min_path = Some(state.path);
			}
			continue;
		}
		if state.cost() >= min_cost {
			continue;
		}
		let position = state.position();
		if visited.contains(&(position, state.recursion_level)) {
			continue;
		}
		visited.insert((position, state.recursion_level));
		println!(
			"\x1b[1A\x1b[Kmin: {} / visited: {} / position: {} / recursion: {} / to go: {}",
			min_cost,
			visited.len(),
			position,
			state.recursion_level,
			heap.len()
		);

		let neighbours = EdgeNeighboursIndexesProvider::new(position).collect::<Vec<_>>();
		for neighbour in neighbours {
			let mut recursion_level = state.recursion_level;
			let neighbour = match map.tiles[neighbour.x + neighbour.y * map.width] {
				Tile::Wall | Tile::Void => continue,
				Tile::OpenPassage => neighbour,
				Tile::Portal(_) => {
					let other = match map.find_other_portal(neighbour) {
						Some(point) => point,
						None => continue,
					};
					if is_outer_portal(map, neighbour) {
						if recursion_level == 0 {
							continue;
						}
						recursion_level -= 1;
					} else {
						recursion_level += 1;
					}

					other
				}
			};
			let new_state = State {
				path: state
					.path
					.iter()
					.copied()
					.chain(std::iter::once(neighbour))
					.collect(),
				recursion_level,
			};
			heap.push(new_state);
		}
	}
	min_path
}

fn is_outer_portal(map: &Map, portal_position: Point<usize>) -> bool {
	portal_position.x < 2
		|| portal_position.x > map.width - 3
		|| portal_position.y < 2
		|| portal_position.y > map.height - 3
}

pub fn get_shortest_path_cost(map: &Map) -> usize {
	let path = get_shortest_path(map).expect("did not find shortest path through maze");
	path.len() - 1
}

#[cfg(test)]
mod tests {
	use super::get_shortest_path_cost;
	use crate::parse_map;

	#[test]
	fn test_get_shortest_path_cost() {
		fn run_test(version: u32, expected: usize) {
			aoc_utils::test::assert_solution_from_example(
				|lines| {
					let map = parse_map(lines)?;
					Ok(get_shortest_path_cost(&map))
				},
				aoc_utils::test::ExampleInputFilePath::Custom(
					format!("puzzle/example_{}_part_2.txt", version).into(),
				),
				expected,
			)
			.expect(&format!("could not run example {}", version));
		}

		run_test(1, 396);
	}
}
