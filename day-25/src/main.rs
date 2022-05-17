use std::io::BufRead;

use intcode_computer::{Computer, ComputerOutput};

struct AsciiInput {
	message: String,
	index: usize,
}

impl AsciiInput {
	fn new(message: &str) -> Self {
		Self {
			message: String::from(message),
			index: 0,
		}
	}

	fn is_fully_sent(&self) -> bool {
		self.index + 1 > self.message.len()
	}

	fn set_message(&mut self, message: &str) {
		self.message = String::from(message);
		self.index = 0;
	}
}

impl std::iter::Iterator for AsciiInput {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		if self.is_fully_sent() {
			None
		} else {
			let character = self.message.chars().nth(self.index).unwrap();
			self.index += 1;
			Some(character as u8 as i64)
		}
	}
}

struct AsciiOutput(Vec<i64>);

impl Default for AsciiOutput {
	fn default() -> Self {
		Self::new()
	}
}

impl AsciiOutput {
	fn new() -> Self {
		Self(vec![])
	}

	fn has_line(&self) -> bool {
		match self.0.last() {
			Some(value) => *value == b'\n' as i64,
			None => false,
		}
	}

	fn clear_lines(&mut self) -> Option<String> {
		if !self.has_line() {
			None
		} else {
			let result = self
				.0
				.iter()
				.copied()
				.map(|value| value as u8 as char)
				.collect::<String>();
			self.0.clear();
			Some(result)
		}
	}
}

impl ComputerOutput for AsciiOutput {
	fn output(&mut self, value: i64) {
		self.0.push(value);
	}
}

enum Direction {
	North,
	South,
	East,
	West,
}

impl std::fmt::Display for Direction {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::North => write!(f, "north"),
			Self::South => write!(f, "south"),
			Self::East => write!(f, "east"),
			Self::West => write!(f, "west"),
		}
	}
}

enum Command {
	Movement(Direction),
	Take(String),
	Drop(String),
	ListInventory,
}

impl std::fmt::Display for Command {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Movement(direction) => write!(f, "{}", direction),
			Self::Take(item) => write!(f, "take {}", item),
			Self::Drop(item) => write!(f, "drop {}", item),
			Self::ListInventory => write!(f, "inv"),
		}
	}
}

fn command_if_ok(line: &str) -> Option<Command> {
	match line.to_lowercase().as_str() {
		"n" | "north" => Some(Command::Movement(Direction::North)),
		"s" | "south" => Some(Command::Movement(Direction::South)),
		"e" | "east" => Some(Command::Movement(Direction::East)),
		"w" | "west" => Some(Command::Movement(Direction::West)),
		"i" | "inv" | "inventory" => Some(Command::ListInventory),
		_ => {
			let mut words = line.split_whitespace();
			let next_word = match words.next() {
				Some(word) => word,
				None => return None,
			};
			match next_word {
				"drop" => {
					let item = words.collect::<Vec<&str>>().join(" ");
					Some(Command::Drop(item))
				}
				"take" => {
					let item = words.collect::<Vec<&str>>().join(" ");
					Some(Command::Take(item))
				}
				_ => None,
			}
		}
	}
}

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;

	let stdin = std::io::stdin();
	let mut input = stdin.lock().lines();

	let mut computer = Computer::new(&program, AsciiInput::new(""), AsciiOutput::new());
	while !computer.is_done() {
		computer.step();
		if computer.output().has_line() {
			if let Some(lines) = computer.output_mut().clear_lines() {
				print!("{}", lines);
				if lines == "Command?\n" {
					let mut command = None;
					while command.is_none() {
						let input_line = match input.next() {
							Some(line) => line?,
							None => return Err("could not input next command".into()),
						};
						command = command_if_ok(&input_line);
					}
					computer
						.input_mut()
						.set_message(&format!("{}\n", command.unwrap()));
				}
			}
		}
	}

	Ok(())
}

#[cfg(test)]
mod tests {}
