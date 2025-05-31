use day_16::FlawedFrequencyTransmission;

fn get_fft_windows(
	line: i32,
	digits_len: i32,
	pattern_len: i32,
) -> impl std::iter::Iterator<Item = (i32, i32, i32)> {
	let value_repetitions = line + 1;
	let initial_pattern = if value_repetitions > 1 {
		vec![(0, value_repetitions - 1, 0)]
	} else {
		vec![]
	};
	let windows = std::iter::empty().chain(initial_pattern);
	let windows = windows.chain(
		(0..((digits_len - value_repetitions + 1) / value_repetitions)).map(move |i| {
			(
				(i + 1) * value_repetitions - 1,
				(i + 2) * value_repetitions - 1,
				(i + 1) % pattern_len,
			)
		}),
	);
	if digits_len % value_repetitions != value_repetitions - 1 {
		windows.chain(vec![(
			digits_len - digits_len % value_repetitions - 1,
			digits_len,
			(digits_len / value_repetitions) % pattern_len,
		)])
	} else {
		windows.chain(vec![])
	}
}

fn fft(digits: &mut [i32], pattern_to_repeat: &[i32]) {
	fn get_partial_sum(partial_sum_buffer: &[i32], start: usize, end: usize) -> i32 {
		if start == 0 {
			partial_sum_buffer[end]
		} else {
			partial_sum_buffer[end] - partial_sum_buffer[start - 1]
		}
	}
	let partial_sum = digits
		.iter()
		.scan(0, |state, &digit| {
			*state += digit;
			Some(*state)
		})
		.collect::<Vec<_>>();

	let digits_len = digits.len() as i32;
	for (digit_index, digit) in digits.iter_mut().enumerate() {
		*digit = 0;
		for (start, end, pattern) in get_fft_windows(
			digit_index as i32,
			digits_len,
			pattern_to_repeat.len() as i32,
		) {
			*digit += get_partial_sum(&partial_sum, start as usize, end as usize - 1)
				* pattern_to_repeat[pattern as usize];
		}
		*digit = digit.abs() % 10;
	}
}

fn main() -> aoc_utils::Result {
	let digits = aoc_utils::input::try_read_single_line()?
		.chars()
		.filter_map(|character| character.to_digit(10))
		.map(|value| value as i32)
		.collect::<Vec<_>>();

	let mut fft = FlawedFrequencyTransmission::new(&digits, &[0, 1, 0, -1]);
	let first_eight_digits = fft.nth(99).unwrap()[..8]
		.iter()
		.filter_map(|digit| char::from_digit(*digit as u32, 10))
		.collect::<String>();
	println!(
		"eight digits: {}",
		aoc_utils::output::highlight(first_eight_digits)
	);

	let offset = digits[..7]
		.iter()
		.fold(0, |acc, current| acc * 10 + *current as usize);
	let length = 10_000 * digits.len();
	let mut digits = digits
		.into_iter()
		.cycle()
		.take(length)
		.collect::<Vec<i32>>();
	for step in 1..=100 {
		eprintln!("step: {}", step);
		crate::fft(&mut digits, &[0, 1, 0, -1]);
	}
	let first_eight_digits = digits[offset..offset + 8]
		.iter()
		.filter_map(|digit| char::from_digit(*digit as u32, 10))
		.collect::<String>();
	println!(
		"eight digits: {}",
		aoc_utils::output::highlight(first_eight_digits)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::fft;

	#[test]
	fn test_fft() {
		let mut digits = vec![1, 2, 3, 4, 5, 6, 7, 8];

		fft(&mut digits, &[0, 1, 0, -1]);
		assert_eq!(digits, vec![4, 8, 2, 2, 6, 1, 5, 8]);

		fft(&mut digits, &[0, 1, 0, -1]);
		assert_eq!(digits, vec![3, 4, 0, 4, 0, 4, 3, 8,]);

		fft(&mut digits, &[0, 1, 0, -1]);
		assert_eq!(digits, vec![0, 3, 4, 1, 5, 5, 1, 8,]);

		fft(&mut digits, &[0, 1, 0, -1]);
		assert_eq!(digits, vec![0, 1, 0, 2, 9, 4, 9, 8,]);
	}
}
