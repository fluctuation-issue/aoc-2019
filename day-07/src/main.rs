use day_07::{find_largest_output_signal, find_largest_output_signal_using_feedback};

fn main() -> aoc_utils::Result {
	let program = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read first puzzle input line")??
		.split(',')
		.filter_map(|component| {
			let component = component.trim();
			if component.is_empty() {
				None
			} else {
				Some(component.parse::<i64>())
			}
		})
		.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;
	let largest_output_signal = find_largest_output_signal(&program);
	println!(
		"largest output signal sent to thrusters: {}",
		aoc_utils::output::highlight(largest_output_signal)
	);

	let largest_output_signal_using_feedback = find_largest_output_signal_using_feedback(&program);
	println!(
		"largest output signal sent to thrusters using feedback: {}",
		aoc_utils::output::highlight(largest_output_signal_using_feedback)
	);

	Ok(())
}
