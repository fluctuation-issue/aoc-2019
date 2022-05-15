use intcode_computer::{Computer, StackOutput};
use std::collections::HashMap;

#[derive(Debug)]
enum Tile {
	Empty,
	Wall,
	Block,
	HorizontalPaddle,
	Ball,
}

impl std::convert::TryFrom<i64> for Tile {
	type Error = &'static str;
	fn try_from(tile_int: i64) -> Result<Self, Self::Error> {
		match tile_int {
			0 => Ok(Tile::Empty),
			1 => Ok(Tile::Wall),
			2 => Ok(Tile::Block),
			3 => Ok(Tile::HorizontalPaddle),
			4 => Ok(Tile::Ball),
			_ => Err("unexpected tile int"),
		}
	}
}

fn read_tiles(outputs: &[i64]) -> HashMap<(i64, i64), Tile> {
	let mut tiles = HashMap::new();
	for chunk in outputs.chunks(3) {
		let x = chunk[0];
		let y = chunk[1];
		let tile_int = chunk[2];
		let tile = Tile::try_from(tile_int).unwrap();
		tiles.insert((x, y), tile);
	}
	tiles
}

fn get_number_of_blocks_initial_state(program: &[i64]) -> usize {
	let mut computer = Computer::new(program, std::iter::empty(), StackOutput::default());
	computer.execute();

	let tiles = read_tiles(computer.output().get_outputs());
	tiles
		.values()
		.filter(|tile| matches!(tile, Tile::Block))
		.count()
}

#[derive(Copy, Clone, Debug)]
enum JoystickPosition {
	Neutral,
	Left,
	Right,
}

impl std::convert::From<JoystickPosition> for i64 {
	fn from(position: JoystickPosition) -> i64 {
		match position {
			JoystickPosition::Neutral => 0,
			JoystickPosition::Left => -1,
			JoystickPosition::Right => 1,
		}
	}
}

#[derive(Clone)]
struct PongInput {
	position: JoystickPosition,
}

impl std::iter::Iterator for PongInput {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		Some(self.position.into())
	}
}

fn all_blocks_have_been_destroyed(tiles: &HashMap<(i64, i64), Tile>) -> bool {
	!tiles.values().any(|tile| matches!(tile, Tile::Block))
}

fn get_score_after_destroying_all_blocks(program: &[i64]) -> i64 {
	let mut paddle_position = (0, 0);
	let mut ball_position = (0, 0);
	let mut computer = Computer::new(
		program,
		PongInput {
			position: JoystickPosition::Neutral,
		},
		StackOutput::default(),
	);
	computer.write_memory(0, 2);
	let mut all_blocks_cleared = false;
	let mut score = 0;
	let mut tiles = HashMap::new();
	while !computer.is_done() || !all_blocks_cleared {
		computer.step();
		if computer.output().get_outputs().len() == 3 {
			let output = computer.output().get_outputs();
			let x = output[0];
			let y = output[1];
			let tile_int = output[2];
			if x == -1 && y == 0 {
				score = tile_int;
			} else {
				let tile = Tile::try_from(tile_int).unwrap();
				let did_update_position = match tile {
					Tile::Ball => {
						ball_position = (x, y);
						true
					}
					Tile::HorizontalPaddle => {
						paddle_position = (x, y);
						true
					}
					_ => false,
				};
				if did_update_position {
					let new_joystick_position = match paddle_position.0.cmp(&ball_position.0) {
						std::cmp::Ordering::Less => JoystickPosition::Right,
						std::cmp::Ordering::Equal => JoystickPosition::Neutral,
						std::cmp::Ordering::Greater => JoystickPosition::Left,
					};
					computer.input_mut().position = new_joystick_position;
				}
				tiles.insert((x, y), tile);
			}
			computer.output_mut().clear();
			all_blocks_cleared = all_blocks_have_been_destroyed(&tiles);
		}
	}
	score
}

fn main() -> aoc_utils::Result {
	let line = &aoc_utils::input::try_read_single_line()?;
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(line, ",")
		.map(|component| component.parse::<i64>())
		.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;

	let number_of_blocks_initial_state = get_number_of_blocks_initial_state(&program);
	println!(
		"number of blocks initial state: {}",
		aoc_utils::output::highlight(number_of_blocks_initial_state)
	);

	let score = get_score_after_destroying_all_blocks(&program);
	println!(
		"score after destroying all blocks: {}",
		aoc_utils::output::highlight(score)
	);

	Ok(())
}

#[cfg(test)]
mod tests {}
