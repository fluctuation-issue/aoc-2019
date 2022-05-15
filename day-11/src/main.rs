use intcode_computer::{Computer, StackOutput};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

enum Direction {
	Right,
	Left,
	Up,
	Down,
}

impl Direction {
	fn turning_right(&self) -> Self {
		match self {
			Self::Right => Self::Down,
			Self::Down => Self::Left,
			Self::Left => Self::Up,
			Self::Up => Self::Right,
		}
	}

	fn turning_left(&self) -> Self {
		match self {
			Self::Right => Self::Up,
			Self::Up => Self::Left,
			Self::Left => Self::Down,
			Self::Down => Self::Right,
		}
	}

	fn offset(&self) -> (i32, i32) {
		match self {
			Self::Right => (1, 0),
			Self::Left => (-1, 0),
			Self::Down => (0, -1),
			Self::Up => (0, 1),
		}
	}
}

enum PanelColor {
	Black,
	White,
}

struct RobotCamera {
	is_over_black_panel: Rc<RefCell<bool>>,
}

impl RobotCamera {
	fn new(is_over_black_panel: &Rc<RefCell<bool>>) -> Self {
		Self {
			is_over_black_panel: Rc::clone(is_over_black_panel),
		}
	}
}

impl std::iter::Iterator for RobotCamera {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		if *self.is_over_black_panel.borrow() {
			Some(0)
		} else {
			Some(1)
		}
	}
}

struct RobotVisit {
	visited: HashSet<(i32, i32)>,
	white_panels: HashSet<(i32, i32)>,
}

struct Robot {
	computer: Computer<RobotCamera, StackOutput>,
	outputs_length: usize,
	visited: HashSet<(i32, i32)>,
	white_panels: HashSet<(i32, i32)>,
	coordinates: (i32, i32),
	direction: Direction,
	is_over_black_panel: Rc<RefCell<bool>>,
}

impl Robot {
	fn new(program: &[i64]) -> Self {
		let is_over_black_panel = Rc::new(RefCell::new(true));

		let computer = Computer::new(
			program,
			RobotCamera::new(&is_over_black_panel),
			StackOutput::default(),
		);

		Self {
			computer,
			outputs_length: 0,
			visited: HashSet::new(),
			white_panels: HashSet::new(),
			coordinates: (0, 0),
			direction: Direction::Up,
			is_over_black_panel,
		}
	}

	fn is_done(&self) -> bool {
		self.computer.is_done()
	}

	fn draw(&mut self) {
		while !self.is_done() {
			self.step();
		}
	}

	fn step(&mut self) {
		if self.is_done() {
			return;
		}
		while self.computer.output().get_outputs().len() < self.outputs_length + 2 {
			if self.computer.is_done() {
				return;
			}
			self.computer.step();
		}

		let robot_instruction = [
			self.computer.output().get_outputs()[self.outputs_length],
			self.computer.output().get_outputs()[self.outputs_length + 1],
		];
		self.outputs_length += 2;
		self.visited.insert(self.coordinates);

		let new_panel_color = if robot_instruction[0] == 0 {
			PanelColor::Black
		} else {
			PanelColor::White
		};
		match new_panel_color {
			PanelColor::Black => {
				self.white_panels.remove(&self.coordinates);
			}
			PanelColor::White => {
				self.white_panels.insert(self.coordinates);
			}
		}

		let new_direction = if robot_instruction[1] == 0 {
			self.direction.turning_left()
		} else {
			self.direction.turning_right()
		};
		let offset = new_direction.offset();
		self.direction = new_direction;
		self.coordinates.0 += offset.0;
		self.coordinates.1 += offset.1;

		*self.is_over_black_panel.borrow_mut() = !self.white_panels.contains(&self.coordinates);
	}
}

fn robot_draw(program: &[i64], start_on_white_panel: bool) -> RobotVisit {
	let mut robot = Robot::new(program);
	if start_on_white_panel {
		robot.white_panels.insert((0, 0));
		*robot.is_over_black_panel.borrow_mut() = false;
	}
	robot.draw();
	RobotVisit {
		visited: robot.visited,
		white_panels: robot.white_panels,
	}
}

fn main() -> aoc_utils::Result {
	let first_line = aoc_utils::input::try_read_single_line()?;
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(&first_line, ",")
		.map(|component| component.parse::<i64>())
		.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;
	let robot_visit = robot_draw(&program, false);
	println!(
		"different visited locations: {}",
		aoc_utils::output::highlight(robot_visit.visited.len()),
	);

	let robot_visit_starting_on_white_panel = robot_draw(&program, true);
	let (min_x, max_x, min_y, max_y) = robot_visit_starting_on_white_panel
		.white_panels
		.iter()
		.fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, current| {
			(
				std::cmp::min(acc.0, current.0),
				std::cmp::max(acc.1, current.0),
				std::cmp::min(acc.2, current.1),
				std::cmp::max(acc.3, current.1),
			)
		});

	for y in (min_y..=max_y).rev() {
		for x in min_x..=max_x {
			let is_white = robot_visit_starting_on_white_panel
				.white_panels
				.contains(&(x, y));
			print!("{}", if is_white { '#' } else { '.' });
		}
		println!();
	}

	Ok(())
}
