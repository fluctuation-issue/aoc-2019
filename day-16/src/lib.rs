struct RepeatingPattern {
	values: Vec<i32>,
}

impl RepeatingPattern {
	fn repeating_each_value(&self, n: usize) -> RepeatingPatternIterator {
		RepeatingPatternIterator {
			values: &self.values,
			current_index: 0,
			value_repetitions: n,
		}
	}
}

struct RepeatingPatternIterator<'a> {
	values: &'a [i32],
	current_index: usize,
	value_repetitions: usize,
}

impl<'a> std::iter::Iterator for RepeatingPatternIterator<'a> {
	type Item = i32;
	fn next(&mut self) -> Option<Self::Item> {
		let result = self.values[self.current_index / self.value_repetitions];
		self.current_index += 1;
		if self.current_index + 1 > self.value_repetitions * self.values.len() {
			self.current_index = 0;
		}
		Some(result)
	}
}

pub struct FlawedFrequencyTransmission {
	repeat_pattern: RepeatingPattern,
	digits: Vec<i32>,
	buffer: Vec<i32>,
	use_buffer_as_target: bool,
}

impl std::iter::Iterator for FlawedFrequencyTransmission {
	type Item = Vec<i32>;
	fn next(&mut self) -> Option<Self::Item> {
		let (target, input): (&mut Vec<i32>, &[i32]) = if self.use_buffer_as_target {
			(&mut self.buffer, &self.digits)
		} else {
			(&mut self.digits, &self.buffer)
		};
		for (position, target_value) in target.iter_mut().enumerate() {
			let sum = input
				.iter()
				.zip(
					self.repeat_pattern
						.repeating_each_value(position + 1)
						.skip(1),
				)
				.map(|(a, b)| a * b)
				.sum::<i32>();
			*target_value = (sum % 10).abs();
		}
		self.use_buffer_as_target = !self.use_buffer_as_target;
		Some(target.clone())
	}
}

impl FlawedFrequencyTransmission {
	pub fn new(digits: &[i32], repeat_pattern: &[i32]) -> Self {
		Self {
			digits: digits.iter().copied().collect(),
			repeat_pattern: RepeatingPattern {
				values: repeat_pattern.iter().copied().collect(),
			},
			buffer: vec![0; digits.len()],
			use_buffer_as_target: true,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{FlawedFrequencyTransmission, RepeatingPatternIterator};

	#[test]
	fn test_repeating_pattern_iterator() {
		let values = vec![1, 2, 3];
		let mut it = RepeatingPatternIterator {
			values: &values,
			current_index: 0,
			value_repetitions: 1,
		};
		assert_eq!(it.next(), Some(1));
		assert_eq!(it.next(), Some(2));
		assert_eq!(it.next(), Some(3));
		assert_eq!(it.next(), Some(1));
		assert_eq!(it.next(), Some(2));
		assert_eq!(it.next(), Some(3));

		let mut it = RepeatingPatternIterator {
			values: &values,
			current_index: 0,
			value_repetitions: 2,
		};
		assert_eq!(it.next(), Some(1));
		assert_eq!(it.next(), Some(1));
		assert_eq!(it.next(), Some(2));
		assert_eq!(it.next(), Some(2));
		assert_eq!(it.next(), Some(3));
		assert_eq!(it.next(), Some(3));
		assert_eq!(it.next(), Some(1));
	}

	#[test]
	fn test_simple_flawed_frequency_transmission() {
		let mut fft = FlawedFrequencyTransmission::new(&[1, 2, 3, 4, 5, 6, 7, 8], &[0, 1, 0, -1]);
		assert_eq!(fft.next(), Some(vec![4, 8, 2, 2, 6, 1, 5, 8]));
		assert_eq!(fft.next(), Some(vec![3, 4, 0, 4, 0, 4, 3, 8,]));
		assert_eq!(fft.next(), Some(vec![0, 3, 4, 1, 5, 5, 1, 8,]));
		assert_eq!(fft.next(), Some(vec![0, 1, 0, 2, 9, 4, 9, 8,]));
	}

	#[test]
	fn test_large_flawed_frequency_transmission() {
		let fft = FlawedFrequencyTransmission::new(
			&[
				8, 0, 8, 7, 1, 2, 2, 4, 5, 8, 5, 9, 1, 4, 5, 4, 6, 6, 1, 9, 0, 8, 3, 2, 1, 8, 6, 4,
				5, 5, 9, 5,
			],
			&[0, 1, 0, -1],
		);
		assert_eq!(fft.skip(99).next().unwrap()[..8], [2, 4, 1, 7, 6, 1, 7, 6]);

		let fft = FlawedFrequencyTransmission::new(
			&[
				1, 9, 6, 1, 7, 8, 0, 4, 2, 0, 7, 2, 0, 2, 2, 0, 9, 1, 4, 4, 9, 1, 6, 0, 4, 4, 1, 8,
				9, 9, 1, 7,
			],
			&[0, 1, 0, -1],
		);
		assert_eq!(fft.skip(99).next().unwrap()[..8], [7, 3, 7, 4, 5, 4, 1, 8]);

		let fft = FlawedFrequencyTransmission::new(
			&[
				6, 9, 3, 1, 7, 1, 6, 3, 4, 9, 2, 9, 4, 8, 6, 0, 6, 3, 3, 5, 9, 9, 5, 9, 2, 4, 3, 1,
				9, 8, 7, 3,
			],
			&[0, 1, 0, -1],
		);
		assert_eq!(fft.skip(99).next().unwrap()[..8], [5, 2, 4, 3, 2, 1, 3, 3]);
	}
}
