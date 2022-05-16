use intcode_computer::{Computer, StackOutput};

struct AsciiInput<'a> {
	input: &'a str,
	index: usize,
}

impl<'a> AsciiInput<'a> {
	fn new(input: &'a str) -> Self {
		Self { input, index: 0 }
	}

	fn did_finish_writting(&self) -> bool {
		self.index + 1 > self.input.len()
	}
}

impl<'a> std::iter::Iterator for AsciiInput<'a> {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		if self.did_finish_writting() {
			None
		} else {
			let result = self.input.chars().nth(self.index).unwrap() as u8 as i64;
			self.index += 1;
			Some(result)
		}
	}
}

fn droid_investigate(program: &[i64], droid_instructions: &str) -> aoc_utils::Result {
	let mut computer = Computer::new(
		program,
		AsciiInput::new(droid_instructions),
		StackOutput::default(),
	);
	computer.execute();

	let outputs = computer.output().get_outputs();
	if outputs.is_empty() {
		Err("spring droid dit not produce any output".into())
	} else {
		let last = *outputs.last().unwrap();
		let last_is_damage = !(0..=255).contains(&last) || !(last as u8 as char).is_ascii();

		if last_is_damage {
			println!(
				"hull did endure {} damage",
				aoc_utils::output::highlight(last)
			);

			Ok(())
		} else {
			let output = computer
				.output()
				.get_outputs()
				.iter()
				.map(|out| *out as u8 as char)
				.collect::<String>();

			println!("{}: {}", computer.output().get_outputs().len(), output);
			Err("it appears that the droid did not make it until the end".into())
		}
	}
}

fn droid_walk(program: &[i64]) -> aoc_utils::Result {
	droid_investigate(
		program,
		r#"NOT C J
AND D J
NOT A T
AND D T
OR T J
WALK
"#,
	)
}

fn droid_run(program: &[i64]) -> aoc_utils::Result {
	droid_investigate(
		program,
		r#"NOT A T
NOT B J
OR J T
NOT C J
OR T J
AND D J
NOT E T
AND H T
OR E T
AND T J
RUN
"#,
	)
}

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;

	droid_walk(&program)?;
	droid_run(&program)
}
