use intcode_computer::{Computer, ComputerOutput};

struct LastOutputValue {
	value: i32,
}

impl ComputerOutput for LastOutputValue {
	fn output(&mut self, value: i32) {
		self.value = value;
	}
}

fn main() -> aoc_utils::Result {
	let program = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read puzzle first line")??
		.split(',')
		.filter_map(|component| {
			let component = component.trim();
			if component.is_empty() {
				None
			} else {
				Some(component.parse::<i32>())
			}
		})
		.collect::<Result<Vec<i32>, std::num::ParseIntError>>()?;
	let last_output_value = LastOutputValue { value: 0 };
	let mut computer = Computer::new(&program, std::iter::repeat(1), last_output_value);
	computer.execute();
	println!(
		"diagnostic code is: \x1b[34m{}\x1b[0m",
		computer.output().value
	);

	let last_output_value = LastOutputValue { value: 0 };
	let mut computer = Computer::new(&program, std::iter::repeat(5), last_output_value);
	computer.execute();
	println!(
		"diagnostic code using air conditioner is: \x1b[34m{}\x1b[0m",
		computer.output().value
	);

	Ok(())
}

#[cfg(test)]
mod tests {}
