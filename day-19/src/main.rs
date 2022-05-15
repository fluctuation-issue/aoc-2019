use intcode_computer::{Computer, StackOutput};

#[derive(Clone)]
struct BeamPictureInput {
	x: i64,
	y: i64,
	output_x: bool,
}

impl std::iter::Iterator for BeamPictureInput {
	type Item = i64;
	fn next(&mut self) -> Option<Self::Item> {
		if self.output_x {
			self.output_x = false;
			Some(self.x)
		} else {
			Some(self.y)
		}
	}
}

fn get_points_affected_by_traction_in_area_iter<It: std::iter::Iterator<Item = bool>>(
	iter: It,
) -> usize {
	iter.filter(|affected| *affected).count()
}

fn get_points_affected_by_traction_in_area_iter_ref<
	'a,
	It: std::iter::Iterator<Item = &'a bool>,
>(
	iter: It,
) -> usize {
	get_points_affected_by_traction_in_area_iter(iter.copied())
}

fn get_points_affected_by_traction_in_area(area: &[bool]) -> usize {
	get_points_affected_by_traction_in_area_iter_ref(area.iter())
}

fn get_points_affected_by_traction(scanner: &Scanner, area_size: usize) -> usize {
	get_points_affected_by_traction_in_area(&scanner.scan_area(0, 0, area_size, area_size))
}

struct Scanner {
	computer: Computer<BeamPictureInput, StackOutput>,
}

impl Scanner {
	fn new(program: &[i64]) -> Self {
		Self {
			computer: Computer::new(
				program,
				BeamPictureInput {
					x: 0,
					y: 0,
					output_x: true,
				},
				StackOutput::default(),
			),
		}
	}

	fn is_in_beam(&self, x: usize, y: usize) -> bool {
		let mut computer = self.computer.clone();
		let input = computer.input_mut();
		input.x = x as i64;
		input.y = y as i64;
		input.output_x = true;

		while computer.output().get_outputs().is_empty() {
			computer.step();
		}
		computer.output().get_outputs()[0] == 1
	}

	fn scan_area(&self, start_x: usize, start_y: usize, width: usize, height: usize) -> Vec<bool> {
		let mut result = vec![false; width * height];
		for y in start_y..start_y + height {
			for x in start_x..start_x + width {
				result[x - start_x + (y - start_y) * width] = self.is_in_beam(x, y);
			}
		}
		result
	}
}

fn print_area(area: &[bool], width: usize, height: usize) {
	for y in 0..height {
		for x in 0..width {
			print!("{}", if area[x + y * height] { '#' } else { '.' });
		}
		println!();
	}
}

fn move_area(
	scanner: &Scanner,
	width: usize,
	height: usize,
	offset: &mut (usize, usize),
	area: &mut Vec<bool>,
	current_points_count_in_beam: &mut usize,
) {
	let points_count_first_row_in_beam = get_points_affected_by_traction_in_area(&area[..width]);
	let points_count_first_column_in_beam =
		get_points_affected_by_traction_in_area_iter((0..height).map(|y| area[y * width]));

	let points_new_row = (0..width + 1)
		.map(|x| scanner.is_in_beam(x + offset.0, offset.1 + height))
		.collect::<Vec<bool>>();
	let points_new_column = (0..height + 1)
		.map(|y| scanner.is_in_beam(offset.0 + width, y + offset.1))
		.collect::<Vec<bool>>();

	let points_count_moving_right = *current_points_count_in_beam
		- points_count_first_column_in_beam
		+ get_points_affected_by_traction_in_area(&points_new_column[..height]);
	let points_count_moving_down = *current_points_count_in_beam - points_count_first_row_in_beam
		+ get_points_affected_by_traction_in_area(&points_new_row[..width]);
	let points_count_moving_down_right = *current_points_count_in_beam
		+ if area[0] { 1 } else { 0 }
		- points_count_first_row_in_beam
		- points_count_first_column_in_beam
		+ get_points_affected_by_traction_in_area(&points_new_row[1..])
		+ get_points_affected_by_traction_in_area(&points_new_column[1..height]);

	if points_count_moving_right
		> std::cmp::max(points_count_moving_down, points_count_moving_down_right)
	{
		offset.0 += 1;
		update_area_moving_right(width, height, area, &points_new_column[..height]);
	} else if points_count_moving_down
		> std::cmp::max(points_count_moving_right, points_count_moving_down_right)
	{
		offset.1 += 1;
		update_area_moving_down(width, height, area, &points_new_row[..width]);
	} else {
		offset.0 += 1;
		offset.1 += 1;
		update_area_moving_down_right(
			width,
			height,
			area,
			&points_new_column[1..],
			&points_new_row[1..],
		);
	}
	*current_points_count_in_beam = get_points_affected_by_traction_in_area(area);
}

fn update_area_moving_right(
	width: usize,
	height: usize,
	area: &mut [bool],
	points_new_column: &[bool],
) {
	assert_eq!(points_new_column.len(), height);
	for y in 0..height {
		for x in 1..width {
			area[(x - 1) + y * width] = area[x + y * width];
		}
	}

	for y in 0..height {
		area[(width - 1) + y * width] = points_new_column[y];
	}
}

fn update_area_moving_down(
	width: usize,
	height: usize,
	area: &mut [bool],
	points_new_row: &[bool],
) {
	assert_eq!(points_new_row.len(), width);
	for x in 0..width {
		for y in 1..height {
			area[x + (y - 1) * width] = area[x + y * width];
		}
	}

	for x in 0..width {
		area[x + (height - 1) * width] = points_new_row[x];
	}
}

fn update_area_moving_down_right(
	width: usize,
	height: usize,
	area: &mut [bool],
	points_new_column: &[bool],
	points_new_row: &[bool],
) {
	assert_eq!(points_new_column.len(), height);
	assert_eq!(points_new_row.len(), width);
	for y in 1..height {
		for x in 1..width {
			area[(x - 1) + (y - 1) * width] = area[x + y * width];
		}
	}

	for y in 0..height {
		area[(width - 1) + y * width] = points_new_column[y];
	}
	for x in 0..width - 1 {
		area[x + (height - 1) * width] = points_new_row[x];
	}
}

fn find_closest_point_fitting_100_square(scanner: &Scanner) -> usize {
	const SQUARE_SIZE: usize = 100;

	let mut offset = (0, 0);
	let mut area = scanner.scan_area(0, 0, SQUARE_SIZE, SQUARE_SIZE);
	let mut current_points_count_in_beam = get_points_affected_by_traction_in_area(&area);

	println!("initial state");
	print_area(&area, SQUARE_SIZE, SQUARE_SIZE);

	while current_points_count_in_beam < SQUARE_SIZE * SQUARE_SIZE {
		print!("\x1b[{}A\x1b[K", SQUARE_SIZE + 1);
		move_area(
			scanner,
			SQUARE_SIZE,
			SQUARE_SIZE,
			&mut offset,
			&mut area,
			&mut current_points_count_in_beam,
		);
		println!("offset: {} {}", offset.0, offset.1);
		print_area(&area, SQUARE_SIZE, SQUARE_SIZE);
	}

	offset.0 * 10_000 + offset.1
}

fn main() -> aoc_utils::Result {
	let program = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<i64>())
	.collect::<Result<Vec<i64>, std::num::ParseIntError>>()?;

	let scanner = Scanner::new(&program);

	let points_affected_by_traction = get_points_affected_by_traction(&scanner, 50);
	println!(
		"points affected by traction: {}",
		aoc_utils::output::highlight(points_affected_by_traction)
	);

	let closest_point = find_closest_point_fitting_100_square(&scanner);
	println!(
		"closest point score: {}",
		aoc_utils::output::highlight(closest_point)
	);

	Ok(())
}
