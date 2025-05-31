use intcode_computer::{Computer, StackOutput};

use super::{find_intersections_map, retrieve_map};

mod clean_path;

pub fn clean_scaffold(program: &[i64]) -> aoc_utils::Result<i64> {
	let map = retrieve_map(program)?;
	let intersections_map = find_intersections_map(&map);
	let candidate_paths = clean_path::get_clean_paths(&intersections_map);

    for path in candidate_paths {
        let path = path.iter().map(|movement_instruction| movement_instruction.to_string()).collect::<Vec<String>>();
        println!("{}", path.join(","));
    }

	let instructions = std::iter::repeat_n('A', 256).collect::<String>();
	let mut computer = Computer::new(
		program,
		AsciiInput {
			input: &instructions,
			index: 0,
		},
		StackOutput::default(),
	);
	computer.write_memory(0, 2);
	computer.execute();
	Ok(*computer.output().get_outputs().last().unwrap())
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
