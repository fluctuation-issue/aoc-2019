fn run_program(instructions: &[i32], a: i32, b: i32) -> i32 {
	let mut index = 0;
	let mut program = instructions.iter().copied().collect::<Vec<i32>>();
	program[1] = a;
	program[2] = b;
	while index < program.len() {
		match program[index] {
			99 => index = program.len(),
			1 => {
				let a_index = program[index + 1] as usize;
				let b_index = program[index + 2] as usize;
				let target_index = program[index + 3] as usize;
				program[target_index] = program[a_index] + program[b_index];
			}
			2 => {
				let a_index = program[index + 1] as usize;
				let b_index = program[index + 2] as usize;
				let target_index = program[index + 3] as usize;
				program[target_index] = program[a_index] * program[b_index];
			}
			_ => unreachable!("something went wrong"),
		}
		index += 4;
	}
	program[0]
}

fn main() -> aoc_utils::Result {
	let instructions = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read first line")??
		.split(',')
		.map(|component| component.parse::<i32>())
		.collect::<Result<Vec<i32>, std::num::ParseIntError>>()?;

	let program_output = run_program(&instructions, 12, 2);
	println!(
		"value at position 0: {}",
		aoc_utils::output::highlight(program_output)
	);

	for a in 0..100 {
		for b in 0..100 {
			if run_program(&instructions, a, b) == 19690720 {
				println!(
					"noun and verb: {}",
					aoc_utils::output::highlight(100 * a + b)
				);
			}
		}
	}

	Ok(())
}
