use intcode_computer::{Computer, StackOutput};
use path_finding::map_2d::Map;

use super::{find_intersections_map, retrieve_map, IntersectionTile};

mod clean_path;

pub fn clean_scaffold(program: &[i64]) -> aoc_utils::Result<i64> {
	let map = retrieve_map(program)?;
	let intersections_map = find_intersections_map(&map);
	let desired_path = get_clean_path(&intersections_map);
	let desired_path_text = format_movement_instructions(&desired_path);
	eprintln!("Target path: {}", &desired_path_text);

	let movement_functions = identify_movement_functions(&desired_path_text);
	eprintln!("Movement functions: {:?}", movement_functions);

	let movement_routine = create_movement_routine(&desired_path_text, &movement_functions);
	eprintln!("Movement routine: {}", movement_routine);

	let instructions = generate_computer_input(&movement_routine, &movement_functions);
    eprintln!("Program: {}", instructions);
	let mut computer = Computer::new(
		program,
		AsciiInput {
			input: &instructions,
			index: 0,
		},
		StackOutput::default(),
	);
	computer.write_memory(0, 2);
	computer.execute();
	Ok(*computer.output().get_outputs().last().unwrap())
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

fn get_clean_path(
	intersections_map: &Map<IntersectionTile>,
) -> Vec<clean_path::MovementInstruction> {
	let candidate_paths = clean_path::get_clean_paths(intersections_map);
	candidate_paths
		.into_iter()
		.min_by_key(|candidate_path| format_movement_instructions(candidate_path))
		.unwrap()
}

fn format_movement_instructions(instructions: &[clean_path::MovementInstruction]) -> String {
	let components = instructions
		.iter()
		.map(|movement_instruction| movement_instruction.to_string())
		.collect::<Vec<String>>();
	components.join(",")
}

fn identify_movement_functions(cleaned_path: &str) -> [&str; 3] {
	const FUNCTION_LIMIT: usize = 20;

	fn helper<'a>(
		components: Vec<&'a str>,
		buffer: &mut [&'a str; 3],
		result: &mut [&'a str; 3],
		level: usize,
	) -> bool {
		if components.is_empty() {
			return false;
		}
		if level == 2 {
			if components.windows(2).all(|window| window[0] == window[1]) {
				for (destination, source) in result.iter_mut().zip(buffer) {
					*destination = source;
				}
				result[2] = components[0];
				return true;
			}
			return false;
		}
		for check_component in &components {
			for comma_index in std::iter::once(check_component.len())
				.chain(check_component.rmatch_indices(',').map(|(i, _)| i))
				.filter(|&i| i < FUNCTION_LIMIT)
			{
				let candidate_function = &check_component[..comma_index];
				buffer[level] = candidate_function;
				let new_components = components
					.iter()
					.flat_map(|component| {
						component
							.split(candidate_function)
							.map(|s| s.strip_prefix(",").unwrap_or(s))
							.map(|s| s.strip_suffix(",").unwrap_or(s))
							.filter(|s| !s.is_empty())
					})
					.collect::<Vec<_>>();
				eprintln!("level {} | candidate {}", level, candidate_function);
				eprintln!("{:?}", new_components);
				helper(new_components, buffer, result, level + 1);
			}
		}
		false
	}

	let mut buffer = [""; 3];
	let mut result = [""; 3];
	let _ = helper(vec![&cleaned_path], &mut buffer, &mut result, 0);
	result
}

fn create_movement_routine(mut cleaned_path: &str, movement_functions: &[&str; 3]) -> String {
	let mut components = Vec::new();
	while !cleaned_path.is_empty() {
		for (index, function) in movement_functions.iter().enumerate() {
			if let Some(new_path) = cleaned_path.strip_prefix(&format!("{},", function)) {
				components.push(format!("{}", (b'A' + index as u8) as char));
				cleaned_path = new_path;
				break;
			}
			if let Some(new_path) = cleaned_path.strip_prefix(function) {
				components.push(format!("{}", (b'A' + index as u8) as char));
				cleaned_path = new_path;
				break;
			}
		}
	}
	components.join(",")
}

fn generate_computer_input(main_routine: &str, movement_functions: &[&str; 3]) -> String {
	let mut result = String::from(main_routine) + "\n";
	for function in movement_functions {
		result += &(function.replace('R', "R,").replace('L', "L,") + "\n");
	}
	result += "n\n";
	result
}
