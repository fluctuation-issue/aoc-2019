use intcode_computer::{Computer, StackOutput};

struct NetworkInput {
	network_address: i64,
	stack: Vec<i64>,
	did_send_address: bool,
	index: usize,
	number_of_reads_no_value: usize,
}

impl NetworkInput {
	fn new(address: usize) -> Self {
		Self {
			network_address: address as i64,
			stack: Vec::new(),
			did_send_address: false,
			index: 0,
			number_of_reads_no_value: 0,
		}
	}
}

impl std::iter::Iterator for NetworkInput {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		if !self.did_send_address {
			self.did_send_address = true;
			Some(self.network_address)
		} else if self.index + 1 > self.stack.len() {
			self.number_of_reads_no_value += 1;
			Some(-1)
		} else {
			let result = self.stack[self.index];
			self.index += 1;
			self.number_of_reads_no_value = 0;
			Some(result)
		}
	}
}

fn get_first_y_value_sent_to_255(program: &[i64]) -> i64 {
	let mut computers = Vec::new();
	for address in 0..50 {
		computers.push(Computer::new(
			program,
			NetworkInput::new(address),
			StackOutput::default(),
		));
	}

	for computer in computers.iter_mut() {
		while !computer.input().did_send_address {
			computer.step();
		}
	}

	loop {
		for computer_index in 0..computers.len() {
			let outputs = {
				let computer = &mut computers[computer_index];
				computer.step();
				computer.output().get_outputs()
			};
			if outputs.len() == 3 {
				let (address, x, y) = (outputs[0], outputs[1], outputs[2]);
				if outputs[0] == 255 {
					return y;
				}
				computers[address as usize].input_mut().stack.extend([x, y]);
				computers[computer_index].output_mut().clear();
			}
		}
	}
}

fn get_first_y_value_sent_by_the_nat_to_computer_0_twice(program: &[i64]) -> i64 {
	fn is_network_idle(computers: &[Computer<NetworkInput, StackOutput>]) -> bool {
		computers
			.iter()
			.all(|computer| computer.input().number_of_reads_no_value > 255)
	}

	let mut computers = Vec::new();
	for address in 0..50 {
		computers.push(Computer::new(
			program,
			NetworkInput::new(address),
			StackOutput::default(),
		));
	}

	for computer in computers.iter_mut() {
		while !computer.input().did_send_address {
			computer.step();
		}
	}

	let mut last_y_nat_provided_to_0 = None;
	let mut nat_packet = (0, 0);

	loop {
		for computer_index in 0..computers.len() {
			let previous_outputs_len = computers[computer_index].output().get_outputs().len();
			let outputs = {
				let computer = &mut computers[computer_index];
				computer.step();
				computer.output().get_outputs()
			};
			if outputs.len() == 3 {
				let (address, x, y) = (outputs[0], outputs[1], outputs[2]);
				if address == 255 {
					nat_packet = (x, y);
				} else {
					computers[address as usize].input_mut().stack.extend([x, y]);
				}
				computers[computer_index].output_mut().clear();
				computers[computer_index]
					.input_mut()
					.number_of_reads_no_value = 0;
			} else if outputs.len() != previous_outputs_len {
				computers[computer_index]
					.input_mut()
					.number_of_reads_no_value = 0;
			}
		}

		if is_network_idle(&computers) {
			if Some(nat_packet.1) == last_y_nat_provided_to_0 {
				return nat_packet.1;
			} else {
				last_y_nat_provided_to_0 = Some(nat_packet.1);
				for computer in computers.iter_mut() {
					computer.input_mut().number_of_reads_no_value = 0;
				}
				computers[0]
					.input_mut()
					.stack
					.extend([nat_packet.0, nat_packet.1]);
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

	let y_value_sent_to_255 = get_first_y_value_sent_to_255(&program);
	println!(
		"first y value to be sent to address 255: {}",
		aoc_utils::output::highlight(y_value_sent_to_255)
	);

	let y_value = get_first_y_value_sent_by_the_nat_to_computer_0_twice(&program);
	println!(
		"first y value sent to computer 0 by NAT twice in a row: {}",
		aoc_utils::output::highlight(y_value)
	);

	Ok(())
}

#[cfg(test)]
mod tests {}
