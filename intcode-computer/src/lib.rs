enum Instruction {
	Add,
	Multiply,
	ReadInput,
	WriteOutput,
	JumpIfTrue,
	JumpIfFalse,
	LessThan,
	Equals,
	Halt,
}

enum ParameterMode {
	Immediate,
	Position,
}

impl Instruction {
	fn parameters_count(&self) -> usize {
		match self {
			Self::Add => 3,
			Self::Multiply => 3,
			Self::ReadInput => 1,
			Self::WriteOutput => 1,
			Self::Halt => 0,
			Self::JumpIfTrue => 2,
			Self::JumpIfFalse => 2,
			Self::LessThan => 3,
			Self::Equals => 3,
		}
	}
}

pub trait ComputerOutput {
	fn output(&mut self, value: i32);
}

pub struct Computer<I: std::iter::Iterator<Item = i32>, O: ComputerOutput> {
	program: Vec<i32>,
	instruction_pointer: usize,
	input: I,
	output: O,
}

impl<I: std::iter::Iterator<Item = i32>, O: ComputerOutput> Computer<I, O> {
	pub fn new(program: &[i32], input: I, output: O) -> Self {
		Self {
			program: program.iter().copied().collect(),
			instruction_pointer: 0,
			input,
			output,
		}
	}

	pub fn input(&self) -> &I {
		&self.input
	}

	pub fn output(&self) -> &O {
		&self.output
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
					_ => panic!("invalid parameter mode"),
				}
			})
			.collect::<Vec<ParameterMode>>();
		(instruction, parameter_modes)
	}

	fn read_value_at_address(&self, address: usize) -> i32 {
		self.program[address]
	}

	fn read_parameter(&self, parameter_modes: &[ParameterMode], parameter_index: usize) -> i32 {
		match parameter_modes[parameter_index] {
			ParameterMode::Immediate => {
				self.program[self.instruction_pointer + parameter_index + 1]
			}
			ParameterMode::Position => self.read_value_at_address(
				self.program[self.instruction_pointer + parameter_index + 1] as usize,
			),
		}
	}

	fn write_value_at_address(
		&mut self,
		parameter_modes: &[ParameterMode],
		parameter_index: usize,
		value: i32,
	) {
		assert!(matches!(
			parameter_modes[parameter_index],
			ParameterMode::Position
		));
		let address = self.program[self.instruction_pointer + parameter_index + 1];
		self.program[address as usize] = value;
	}

	fn execute_insruction(
		&mut self,
		instruction: Instruction,
		parameter_modes: &[ParameterMode],
	) -> Option<usize> {
		match instruction {
			Instruction::Halt => Some(self.program.len()),
			Instruction::Add => {
				self.write_value_at_address(
					parameter_modes,
					2,
					self.read_parameter(parameter_modes, 0)
						+ self.read_parameter(parameter_modes, 1),
				);
				None
			}
			Instruction::Multiply => {
				self.write_value_at_address(
					parameter_modes,
					2,
					self.read_parameter(parameter_modes, 0)
						* self.read_parameter(parameter_modes, 1),
				);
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
				self.write_value_at_address(
					parameter_modes,
					2,
					if self.read_parameter(parameter_modes, 0)
						< self.read_parameter(parameter_modes, 1)
					{
						1
					} else {
						0
					},
				);
				None
			}
			Instruction::Equals => {
				self.write_value_at_address(
					parameter_modes,
					2,
					if self.read_parameter(parameter_modes, 0)
						== self.read_parameter(parameter_modes, 1)
					{
						1
					} else {
						0
					},
				);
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
		}
	}

	pub fn is_done(&self) -> bool {
		self.instruction_pointer + 1 > self.program.len()
	}
}
