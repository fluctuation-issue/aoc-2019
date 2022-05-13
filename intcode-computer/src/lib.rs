enum Instruction {
	Add,
	Multiply,
	ReadInput,
	WriteOutput,
	JumpIfTrue,
	JumpIfFalse,
	LessThan,
	Equals,
	AdjustRelativeBase,
	Halt,
}

enum ParameterMode {
	Immediate,
	Position,
	Relative,
}

impl Instruction {
	fn parameters_count(&self) -> usize {
		match self {
			Self::Halt => 0,
			Self::ReadInput | Self::WriteOutput | Self::AdjustRelativeBase => 1,
			Self::JumpIfTrue | Self::JumpIfFalse => 2,
			Self::Add | Self::Multiply | Self::LessThan | Self::Equals => 3,
		}
	}
}

pub trait ComputerOutput {
	fn output(&mut self, value: i64);
}

#[derive(Clone)]
pub struct StackOutput {
	outputs: Vec<i64>,
}

impl ComputerOutput for StackOutput {
	fn output(&mut self, value: i64) {
		self.outputs.push(value);
	}
}

impl Default for StackOutput {
	fn default() -> Self {
		Self::new()
	}
}

impl StackOutput {
	pub fn new() -> Self {
		Self { outputs: vec![] }
	}

	pub fn get_outputs(&self) -> &Vec<i64> {
		&self.outputs
	}

	pub fn clear(&mut self) {
		self.outputs.clear();
	}
}

pub struct Computer<I: std::iter::Iterator<Item = i64>, O: ComputerOutput> {
	program: Vec<i64>,
	relative_base: i64,
	instruction_pointer: usize,
	input: I,
	output: O,
}

impl<I: std::iter::Iterator<Item = i64> + Clone, O: ComputerOutput + Clone> std::clone::Clone
	for Computer<I, O>
{
	fn clone(&self) -> Self {
		Self {
			program: self.program.clone(),
			relative_base: self.relative_base,
			instruction_pointer: self.instruction_pointer,
			input: self.input.clone(),
			output: self.output.clone(),
		}
	}
}

impl<I: std::iter::Iterator<Item = i64>, O: ComputerOutput> Computer<I, O> {
	pub fn new(program: &[i64], input: I, output: O) -> Self {
		Self {
			program: program.iter().copied().collect(),
			relative_base: 0,
			instruction_pointer: 0,
			input,
			output,
		}
	}

	pub fn get_memory(&self) -> &[i64] {
		&self.program
	}

	pub fn get_instruction_pointer(&self) -> usize {
		self.instruction_pointer
	}

	pub fn input(&self) -> &I {
		&self.input
	}

	pub fn input_mut(&mut self) -> &mut I {
		&mut self.input
	}

	pub fn output(&self) -> &O {
		&self.output
	}

	pub fn output_mut(&mut self) -> &mut O {
		&mut self.output
	}

	pub fn execute(&mut self) {
		while !self.is_done() {
			self.step();
		}
	}

	pub fn step(&mut self) {
		if self.is_done() {
			return;
		}
		let (instruction, parameter_modes) = self.get_current_instruction();
		match self.execute_insruction(instruction, &parameter_modes) {
			Some(new_instruction_pointer) => self.instruction_pointer = new_instruction_pointer,
			None => self.instruction_pointer += parameter_modes.len() + 1,
		}
	}

	fn get_current_instruction(&self) -> (Instruction, Vec<ParameterMode>) {
		let current_instruction = self.program[self.instruction_pointer];
		let opcode = current_instruction % 100;
		let instruction = match opcode {
			99 => Instruction::Halt,
			1 => Instruction::Add,
			2 => Instruction::Multiply,
			3 => Instruction::ReadInput,
			4 => Instruction::WriteOutput,
			5 => Instruction::JumpIfTrue,
			6 => Instruction::JumpIfFalse,
			7 => Instruction::LessThan,
			8 => Instruction::Equals,
			9 => Instruction::AdjustRelativeBase,
			_ => panic!("something went wrong"),
		};
		let mut parameter_modes_int = current_instruction / 100;
		let parameter_modes = (0..instruction.parameters_count())
			.map(|_| {
				let mode = parameter_modes_int % 10;
				parameter_modes_int /= 10;
				match mode {
					0 => ParameterMode::Position,
					1 => ParameterMode::Immediate,
					2 => ParameterMode::Relative,
					_ => panic!("invalid parameter mode"),
				}
			})
			.collect::<Vec<ParameterMode>>();
		(instruction, parameter_modes)
	}

	fn read_value_at_address(&mut self, address: usize) -> i64 {
		if address + 1 > self.program.len() {
			self.expand_memory(address + 1);
		}
		self.program[address]
	}

	fn expand_memory(&mut self, size: usize) {
		self.program.resize(size, 0);
	}

	fn read_parameter(&mut self, parameter_modes: &[ParameterMode], parameter_index: usize) -> i64 {
		match parameter_modes[parameter_index] {
			ParameterMode::Immediate => {
				self.program[self.instruction_pointer + parameter_index + 1]
			}
			ParameterMode::Position => self.read_value_at_address(
				self.program[self.instruction_pointer + parameter_index + 1] as usize,
			),
			ParameterMode::Relative => self.read_value_at_address(
				(self.relative_base + self.program[self.instruction_pointer + parameter_index + 1])
					as usize,
			),
		}
	}

	pub fn write_memory(&mut self, address: usize, value: i64) {
		if address + 1 > self.program.len() {
			self.expand_memory(address + 1);
		}
		self.program[address] = value;
	}

	fn write_value_at_address(
		&mut self,
		parameter_modes: &[ParameterMode],
		parameter_index: usize,
		value: i64,
	) {
		let address = match parameter_modes[parameter_index] {
			ParameterMode::Position => {
				self.program[self.instruction_pointer + parameter_index + 1] as usize
			}
			ParameterMode::Relative => {
				(self.program[self.instruction_pointer + parameter_index + 1] + self.relative_base)
					as usize
			}
			_ => panic!("unsupported parameter mode"),
		};
		if address + 1 > self.program.len() {
			self.expand_memory(address + 1);
		}
		self.program[address] = value;
	}

	fn execute_insruction(
		&mut self,
		instruction: Instruction,
		parameter_modes: &[ParameterMode],
	) -> Option<usize> {
		match instruction {
			Instruction::Halt => Some(self.program.len()),
			Instruction::Add => {
				let a = self.read_parameter(parameter_modes, 0);
				let b = self.read_parameter(parameter_modes, 1);
				self.write_value_at_address(parameter_modes, 2, a + b);
				None
			}
			Instruction::Multiply => {
				let a = self.read_parameter(parameter_modes, 0);
				let b = self.read_parameter(parameter_modes, 1);
				self.write_value_at_address(parameter_modes, 2, a * b);
				None
			}
			Instruction::ReadInput => {
				let input_value = self.input.next().expect("ran out of input");
				self.write_value_at_address(parameter_modes, 0, input_value);
				None
			}
			Instruction::WriteOutput => {
				let output_value = self.read_parameter(parameter_modes, 0);
				self.output.output(output_value);
				None
			}
			Instruction::LessThan => {
				let a = self.read_parameter(parameter_modes, 0);
				let b = self.read_parameter(parameter_modes, 1);
				self.write_value_at_address(parameter_modes, 2, if a < b { 1 } else { 0 });
				None
			}
			Instruction::Equals => {
				let a = self.read_parameter(parameter_modes, 0);
				let b = self.read_parameter(parameter_modes, 1);
				self.write_value_at_address(parameter_modes, 2, if a == b { 1 } else { 0 });
				None
			}
			Instruction::JumpIfTrue => {
				if self.read_parameter(parameter_modes, 0) != 0 {
					Some(self.read_parameter(parameter_modes, 1) as usize)
				} else {
					None
				}
			}
			Instruction::JumpIfFalse => {
				if self.read_parameter(parameter_modes, 0) == 0 {
					Some(self.read_parameter(parameter_modes, 1) as usize)
				} else {
					None
				}
			}
			Instruction::AdjustRelativeBase => {
				self.relative_base += self.read_parameter(parameter_modes, 0);
				None
			}
		}
	}

	pub fn is_done(&self) -> bool {
		self.instruction_pointer + 1 > self.program.len()
	}
}
