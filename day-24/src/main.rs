use path_finding::map_2d::{
	generator::{
		AndNeighbourRule, EdgeNeighboursSelector, EqualKindNeighbourRule, MapGenerator,
		MaxKindNeighbourRule, MinKindNeighbourRule, NewTileNeighboursChooser, OrNeighbourRule,
		SizePreservation, NeighbourRulesBuildable
	},
	EdgeNeighboursIndexesProvider,
	Map, Point,
};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct Bug(bool);

impl std::fmt::Display for Bug {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", if self.0 { '#' } else { '.' })
	}
}

#[derive(Debug)]
enum ParseBugError {
	CharacterUnknown(char),
}

impl std::fmt::Display for ParseBugError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::CharacterUnknown(character) => write!(
				f,
				"error parsing bug: character `{}` is not known",
				character
			),
		}
	}
}

impl std::error::Error for ParseBugError {}

impl std::convert::TryFrom<char> for Bug {
	type Error = ParseBugError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'#' => Ok(Self(true)),
			'.' => Ok(Self(false)),
			_ => Err(Self::Error::CharacterUnknown(character)),
		}
	}
}

fn get_biodiversity_rating(map: &Map<Bug>) -> usize {
	let mut result = 0;
	for y in 0..map.height() {
		for x in 0..map.width() {
			if map.get_tile(x, y) == &Bug(true) {
				let biodiversity_points_per_bug = 1 << (x + y * map.width());
				result += biodiversity_points_per_bug;
			}
		}
	}
	result
}

fn find_first_layout_appearing_twice(map: &Map<Bug>) -> Map<Bug> {
	let new_tile_chooser = NewTileNeighboursChooser::new(EdgeNeighboursSelector)
		.adding_rule(
			Bug(true),
			Bug(false),
			OrNeighbourRule::new(
				EqualKindNeighbourRule::new(Bug(true), 0),
				MinKindNeighbourRule::new(Bug(true), 2),
			),
		)
		.adding_rule(
			Bug(false),
			Bug(true),
			AndNeighbourRule::new(
				MinKindNeighbourRule::new(Bug(true), 1),
				MaxKindNeighbourRule::new(Bug(true), 2),
			),
		);

	let mut generated_maps = vec![map.clone()];
	let mut generator = MapGenerator::new(
		map.clone(),
		Bug(false),
		new_tile_chooser,
		SizePreservation::Keep,
	);

	while {
		let new_map = generator.next().unwrap();
		let was_generated = generated_maps.contains(&new_map);
		generated_maps.push(new_map);
		!was_generated
	} {}
	generated_maps.pop().unwrap()
}

struct RecursiveGrid {
	layers: Vec<RecursiveLayer>,
	recursive_position: Point<usize>,
	width: usize,
	height: usize,
}

impl RecursiveGrid {
	fn from_map(map: &Map<Bug>, recursive_position: Point<usize>) -> Self {
		let mut bugs = vec![false; map.width() * map.height()];
		for y in 0..map.height() {
			for x in 0..map.width() {
				bugs[x + y * map.width()] = map.get_tile(x, y).0;
			}
		}
		Self {
			width: map.width(),
			height: map.height(),
			layers: vec![RecursiveLayer { level: 0, bugs }],
			recursive_position,
		}
	}

	fn get_neighbour_coordinates(
		&self,
		layer: i32,
		x: usize,
		y: usize,
	) -> Vec<(i32, Point<usize>)> {
		if Point::new(x, y) == self.recursive_position {
			vec![]
		} else {
			self.get_neighbour_coordinates_within_layer(layer, x, y)
				.into_iter()
				.chain(self.get_neighbour_coordinates_from_lower_level(layer, x, y))
				.chain(self.get_neighbour_coordinates_from_upper_level(layer, x, y))
				.collect()
		}
	}

	fn get_neighbour_coordinates_from_lower_level(
		&self,
		layer_level: i32,
		x: usize,
		y: usize,
	) -> Vec<(i32, Point<usize>)> {
		if x > 0 && x < self.width - 1 && y > 0 && y < self.height - 1 {
			return vec![];
		}
		let lower_level_position = match self.get_layer_position(layer_level).and_then(|level| {
			if level > 0 {
				Some(level - 1)
			} else {
				None
			}
		}) {
			Some(layer_position) => layer_position,
			None => return vec![],
		};
		let lower_level_layer = &self.layers[lower_level_position];
		let mut result = Vec::new();
		if x == 0 {
			result.push((
				lower_level_layer.level,
				Point::new(self.recursive_position.x - 1, self.recursive_position.y),
			));
		}
		if x == self.width - 1 {
			result.push((
				lower_level_layer.level,
				Point::new(self.recursive_position.x + 1, self.recursive_position.y),
			));
		}
		if y == 0 {
			result.push((
				lower_level_layer.level,
				Point::new(self.recursive_position.x, self.recursive_position.y - 1),
			));
		}
		if y == self.height - 1 {
			result.push((
				lower_level_layer.level,
				Point::new(self.recursive_position.x, self.recursive_position.y + 1),
			));
		}
		result
	}

	fn get_neighbour_coordinates_from_upper_level(
		&self,
		layer_level: i32,
		x: usize,
		y: usize,
	) -> Vec<(i32, Point<usize>)> {
		if Point::new(x, y).taxicab_distance_to(&self.recursive_position) != 1 {
			return vec![];
		}
		let upper_level_position = match self.get_layer_position(layer_level).and_then(|position| {
			if position < self.layers.len() - 1 {
				Some(position + 1)
			} else {
				None
			}
		}) {
			Some(layer_position) => layer_position,
			None => return vec![],
		};
		let upper_level_layer = &self.layers[upper_level_position];
		if x == self.recursive_position.x - 1 {
			(0..self.height)
				.map(|y| (upper_level_layer.level, Point::new(0, y)))
				.collect()
		} else if x == self.recursive_position.x + 1 {
			(0..self.height)
				.map(|y| (upper_level_layer.level, Point::new(self.width - 1, y)))
				.collect()
		} else if y == self.recursive_position.y - 1 {
			(0..self.width)
				.map(|x| (upper_level_layer.level, Point::new(x, 0)))
				.collect()
		} else if y == self.recursive_position.y + 1 {
			(0..self.width)
				.map(|x| (upper_level_layer.level, Point::new(x, self.height - 1)))
				.collect()
		} else {
			unreachable!();
		}
	}

	fn get_neighbour_coordinates_within_layer(
		&self,
		layer: i32,
		x: usize,
		y: usize,
	) -> Vec<(i32, Point<usize>)> {
		EdgeNeighboursIndexesProvider::new(Point::new(x, y))
			.filter(|point| {
				point != &self.recursive_position && point.x < self.width && point.y < self.height
			})
			.map(|point| (layer, point))
			.collect()
	}

	fn get_neighbour_bugs_count(&self, layer: i32, x: usize, y: usize) -> usize {
		self.get_neighbour_coordinates(layer, x, y)
			.into_iter()
			.filter(|(layer_level, position)| {
				self.get_layer_at_level(*layer_level).unwrap().bugs
					[position.x + position.y * self.width]
			})
			.count()
	}

	fn get_layer_position(&self, layer_level: i32) -> Option<usize> {
		self.layers
			.iter()
			.position(|layer| layer.level == layer_level)
	}

	fn get_layer_at_level(&self, layer_level: i32) -> Option<&RecursiveLayer> {
		self.layers.iter().find(|layer| layer.level == layer_level)
	}

	fn next_generation(&mut self) {
		assert!(!self.layers.is_empty());
		let first_layer_level = self.layers[0].level;
		self.layers.insert(
			0,
			RecursiveLayer {
				level: first_layer_level - 1,
				bugs: vec![false; self.width * self.height],
			},
		);
		let last_layer_level = self.layers.last().unwrap().level;
		self.layers.push(RecursiveLayer {
			level: last_layer_level + 1,
			bugs: vec![false; self.width * self.height],
		});

		let mut new_layers = self.layers.clone();
		for (layer_index, layer) in self.layers.iter().enumerate() {
			for y in 0..self.height {
				for x in 0..self.width {
					if self.recursive_position == Point::new(x, y) {
						continue;
					}
					let has_bug = layer.bugs[x + y * self.width];
					let neighbour_bugs_count = self.get_neighbour_bugs_count(layer.level, x, y);
					new_layers[layer_index].bugs[x + y * self.width] =
						get_new_bug(has_bug, neighbour_bugs_count);
				}
			}
		}

		if new_layers[0].is_empty() {
			new_layers.remove(0);
		}
		if new_layers.last().unwrap().is_empty() {
			new_layers.pop();
		}
		self.layers = new_layers;
	}

	fn number_of_bugs(&self) -> usize {
		self.layers
			.iter()
			.map(|layer| layer.bugs.iter().filter(|bug| **bug).count())
			.sum::<usize>()
	}
}

fn get_new_bug(previous_bug: bool, neighbour_bugs_count: usize) -> bool {
	// A bug dies (becoming an empty space) unless there is exactly one bug adjacent to it.
	// An empty space becomes infested with a bug if exactly one or two bugs are adjacent to it.
	if previous_bug {
		neighbour_bugs_count == 1
	} else {
		neighbour_bugs_count > 0 && neighbour_bugs_count < 3
	}
}

impl std::fmt::Display for RecursiveGrid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for layer in &self.layers {
			writeln!(f, "Depth: {}", layer.level)?;
			for y in 0..self.height {
				for x in 0..self.width {
					if Point::new(x, y) == self.recursive_position {
						write!(f, "?")?;
					} else {
						write!(
							f,
							"{}",
							if layer.bugs[x + y * self.width] {
								'#'
							} else {
								'.'
							}
						)?;
					}
				}
				writeln!(f)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

#[derive(Clone)]
struct RecursiveLayer {
	level: i32,
	bugs: Vec<bool>,
}

impl RecursiveLayer {
	fn is_empty(&self) -> bool {
		self.bugs.iter().all(|bug| !*bug)
	}
}

fn main() -> aoc_utils::Result {
	let bugs_map = Map::try_from_string_with_default(
		&aoc_utils::input::read_lines_to_vec()?.join("\n"),
		Bug(false),
	)?;

	let first_map_appearing_twice = find_first_layout_appearing_twice(&bugs_map);
	let biodiversity_rating = get_biodiversity_rating(&first_map_appearing_twice);
	println!(
		"biodiversity points per bug for first layout appearing twice: {}",
		aoc_utils::output::highlight(biodiversity_rating)
	);

	let mut recursive_grid = RecursiveGrid::from_map(
		&bugs_map,
		Point::new(bugs_map.width() / 2, bugs_map.height() / 2),
	);
	for _ in 0..200 {
		recursive_grid.next_generation();
	}
	println!(
		"number of bugs in recursive grid after 200 minutes: {}",
		aoc_utils::output::highlight(recursive_grid.number_of_bugs())
	);

	Ok(())
}
