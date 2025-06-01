use path_finding::map_2d::{EdgeNeighboursIndexesProvider, shortest_path::dijkstra, Point};

use super::{Map, Tile};

fn get_shortest_path(map: &Map) -> Option<Vec<Point<usize>>> {
	dijkstra(
		|current_point| {
			EdgeNeighboursIndexesProvider::new(*current_point).filter_map(|neighbour| {
				match map.tiles[neighbour.x + neighbour.y * map.width] {
					Tile::OpenPassage => Some(neighbour),
					Tile::Portal(_) => {
						if neighbour == map.end {
							Some(neighbour)
						} else {
							map.find_other_portal(neighbour)
						}
					}
					Tile::Void | Tile::Wall => None,
				}
			})
		},
		map.start,
		map.end,
	)
}

pub fn get_shortest_path_cost(map: &Map) -> usize {
	get_shortest_path(map)
		.expect("did not find path")
		.len()
		- 1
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
				aoc_utils::test::ExampleInputFilePath::Version(version),
				expected,
			)
			.expect(&format!("could not run example {}", version));
		}

		run_test(1, 23);
		run_test(2, 58);
	}
}
