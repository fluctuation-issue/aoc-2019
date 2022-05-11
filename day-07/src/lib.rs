use combinatorics::permutations;
use intcode_computer::{Computer, ComputerOutput};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct LastValueOutput {
	value: i32,
}

impl ComputerOutput for LastValueOutput {
	fn output(&mut self, value: i32) {
		self.value = value;
	}
}

struct AmplifierInput {
	phase_setting: i32,
	previous_amplifier_signal: i32,
	signal_counter: usize,
}

impl AmplifierInput {
	fn new(phase_setting: i32, previous_amplifier_signal: i32) -> Self {
		Self {
			phase_setting,
			previous_amplifier_signal,
			signal_counter: 0,
		}
	}
}

impl std::iter::Iterator for AmplifierInput {
	type Item = i32;
	fn next(&mut self) -> Option<Self::Item> {
		self.signal_counter += 1;
		match self.signal_counter {
			1 => Some(self.phase_setting),
			2 => Some(self.previous_amplifier_signal),
			_ => None,
		}
	}
}

fn amplify_signal(program: &[i32], amplifier_settings: &[i32], initial_signal: i32) -> i32 {
	let mut previous_signal = initial_signal;
	for amplifier_setting in amplifier_settings {
		let amplifier_input = AmplifierInput::new(*amplifier_setting, previous_signal);
		let last_value_output = LastValueOutput::default();
		let mut amplifier = Computer::new(program, amplifier_input, last_value_output);
		amplifier.execute();
		previous_signal = amplifier.output().value;
	}
	previous_signal
}

fn find_largest_output_signal_using_amplifier<A: Fn(&[i32], &[i32], i32) -> i32>(
	program: &[i32],
	amplifier_settings: &[i32],
	amplifier: A,
) -> i32 {
	let outputs = permutations(amplifier_settings).map(|permuted_amplifier_settings| {
		amplifier(
			program,
			&permuted_amplifier_settings
				.into_iter()
				.copied()
				.collect::<Vec<i32>>(),
			0,
		)
	});
	outputs.max().expect("could not find max output")
}

pub fn find_largest_output_signal(program: &[i32]) -> i32 {
	let amplifier_settings = (0..5).collect::<Vec<i32>>();
	find_largest_output_signal_using_amplifier(program, &amplifier_settings, amplify_signal)
}

struct AmplifierFeedbackInput {
	setting: i32,
	input: Rc<RefCell<i32>>,
	use_setting_value: bool,
}

impl AmplifierFeedbackInput {
	fn new(setting: i32, shared_input: &Rc<RefCell<i32>>) -> Self {
		Self {
			setting,
			input: Rc::clone(shared_input),
			use_setting_value: true,
		}
	}
}

impl std::iter::Iterator for AmplifierFeedbackInput {
	type Item = i32;
	fn next(&mut self) -> Option<Self::Item> {
		if self.use_setting_value {
			self.use_setting_value = false;
			Some(self.setting)
		} else {
			Some(*self.input.borrow())
		}
	}
}

struct AmplifierFeedbackOutput {
	output: Rc<RefCell<Option<i32>>>,
}

impl AmplifierFeedbackOutput {
	fn new(output: &Rc<RefCell<Option<i32>>>) -> Self {
		Self {
			output: Rc::clone(output),
		}
	}
}

impl ComputerOutput for AmplifierFeedbackOutput {
	fn output(&mut self, value: i32) {
		*self.output.borrow_mut() = Some(value);
	}
}

fn amplify_signal_using_feedback(
	program: &[i32],
	amplifier_settings: &[i32],
	initial_signal: i32,
) -> i32 {
	let mut last_output_value = 0;
	let shared_input = Rc::new(RefCell::new(initial_signal));
	let shared_output = Rc::new(RefCell::new(None));
	let mut amplifiers = amplifier_settings
		.iter()
		.copied()
		.map(|setting| {
			Computer::new(
				program,
				AmplifierFeedbackInput::new(setting, &shared_input),
				AmplifierFeedbackOutput::new(&shared_output),
			)
		})
		.collect::<Vec<_>>();
	// run amplifiers until they read their setting value
	for amplifier in amplifiers.iter_mut() {
		while amplifier.input().use_setting_value {
			amplifier.step();
		}
	}
	// run all amplifiers until last one is done
	while !amplifiers.last().unwrap().is_done() {
		// run amplifier until a signal has been written to the output
		for amplifier in amplifiers.iter_mut() {
			*shared_output.borrow_mut() = None;
			while shared_output.borrow().is_none() && !amplifier.is_done() {
				amplifier.step();
			}
			if let Some(output) = *shared_output.borrow() {
				*shared_input.borrow_mut() = output;
			}
		}
		if let Some(output) = *shared_output.borrow() {
			last_output_value = output;
		}
	}
	last_output_value
}

pub fn find_largest_output_signal_using_feedback(program: &[i32]) -> i32 {
	let amplifier_settings = (5..10).collect::<Vec<i32>>();
	find_largest_output_signal_using_amplifier(
		program,
		&amplifier_settings,
		amplify_signal_using_feedback,
	)
}

#[cfg(test)]
mod tests {
	use super::{find_largest_output_signal, find_largest_output_signal_using_feedback};

	#[test]
	fn test_find_largest_output_signal() {
		assert_eq!(
			find_largest_output_signal(&[
				3, 15, 3, 16, 1002, 16, 10, 16, 1, 16, 15, 15, 4, 15, 99, 0, 0
			]),
			43210
		);
		assert_eq!(
			find_largest_output_signal(&[
				3, 23, 3, 24, 1002, 24, 10, 24, 1002, 23, -1, 23, 101, 5, 23, 23, 1, 24, 23, 23, 4,
				23, 99, 0, 0
			]),
			54321
		);
		assert_eq!(
			find_largest_output_signal(&[
				3, 31, 3, 32, 1002, 32, 10, 32, 1001, 31, -2, 31, 1007, 31, 0, 33, 1002, 33, 7, 33,
				1, 33, 31, 31, 1, 32, 31, 31, 4, 31, 99, 0, 0, 0
			]),
			65210
		);
	}

	#[test]
	fn test_find_largest_output_signal_using_feedback() {
		assert_eq!(
			find_largest_output_signal_using_feedback(&[
				3, 26, 1001, 26, -4, 26, 3, 27, 1002, 27, 2, 27, 1, 27, 26, 27, 4, 27, 1001, 28,
				-1, 28, 1005, 28, 6, 99, 0, 0, 5
			]),
			139629729
		);
		assert_eq!(
			find_largest_output_signal_using_feedback(&[
				3, 52, 1001, 52, -5, 52, 3, 53, 1, 52, 56, 54, 1007, 54, 5, 55, 1005, 55, 26, 1001,
				54, -5, 54, 1105, 1, 12, 1, 53, 54, 53, 1008, 54, 0, 55, 1001, 55, 1, 55, 2, 53,
				55, 53, 4, 53, 1001, 56, -1, 56, 1005, 56, 6, 99, 0, 0, 0, 0, 10
			]),
			18216
		);
	}
}
