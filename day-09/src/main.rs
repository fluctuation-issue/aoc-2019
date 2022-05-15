use intcode_computer::{Computer, StackOutput};

fn main() -> aoc_utils::Result {
	let program_line = aoc_utils::input::try_read_single_line()?;
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(&program_line, ",")
		.map(|component| component.parse::<i64>())
		.collect::<Result<Vec<i64>, std::num::ParseIntError>>()
		.map_err(|_| "input needs to be integers")?;
	let mut computer = Computer::new(&program, std::iter::once(1), StackOutput::new());
	computer.execute();
	let boost_keycode = computer
		.output()
		.get_outputs()
		.iter()
		.next()
		.expect("no outputs for test mode");
	println!(
		"test BOOST keycode: {}",
		aoc_utils::output::highlight(boost_keycode)
	);

	let mut computer = Computer::new(&program, std::iter::once(2), StackOutput::new());
	computer.execute();
	let boost_keycode = computer
		.output()
		.get_outputs()
		.iter()
		.next()
		.expect("no outputs for sensor mode");
	println!(
		"sensor BOOST keycode: {}",
		aoc_utils::output::highlight(boost_keycode)
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use intcode_computer::{Computer, StackOutput};

	#[test]
	fn test_quine() {
		let program = vec![
			109, 1, 204, -1, 1001, 100, 1, 100, 1008, 100, 16, 101, 1006, 101, 0, 99,
		];
		let mut computer = Computer::new(&program, std::iter::empty(), StackOutput::new());
		computer.execute();
		assert_eq!(computer.output().get_outputs(), &program);
	}

	#[test]
	fn test_big_output() {
		let program = vec![1102, 34915192, 34915192, 7, 4, 7, 99, 0];
		let mut computer = Computer::new(&program, std::iter::empty(), StackOutput::new());
		computer.execute();
	}

	#[test]
	fn test_output_middle_number() {
		let program = vec![104, 1125899906842624, 99];
		let mut computer = Computer::new(&program, std::iter::empty(), StackOutput::new());
		computer.execute();
		assert_eq!(computer.output().get_outputs(), &vec![1125899906842624]);
	}
}
