use intcode_computer::{Computer, StackOutput};

pub fn clean_scaffold(program: &[i64], main_routine: &str, movement_functions: [&str; 3]) -> i64 {
	let input_instructions = format!(
		"{}\n{}\n{}\n{}\nn\n",
		main_routine, movement_functions[0], movement_functions[1], movement_functions[2]
	);
	let mut computer = Computer::new(
		program,
		AsciiInput {
			input: &input_instructions,
			index: 0,
		},
		StackOutput::default(),
	);
	computer.write_memory(0, 2);
	computer.execute();
	*computer.output().get_outputs().last().unwrap()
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
