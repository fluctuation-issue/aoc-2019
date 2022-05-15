fn get_digits(mut n: u32) -> Vec<u8> {
	if n == 0 {
		vec![0]
	} else {
		let mut result = vec![];
		while n > 0 {
			result.push((n % 10) as u8);
			n /= 10;
		}
		result.reverse();
		result
	}
}

fn is_not_in_decreasing_order(digits: &[u8]) -> bool {
	digits.windows(2).all(|window| window[0] < window[1] + 1)
}

fn has_pair(digits: &[u8]) -> bool {
	digits.windows(2).any(|window| window[0] == window[1])
}

fn password_meets_criteria(n: u32) -> bool {
	let digits = get_digits(n);
	digits.len() == 6 && has_pair(&digits) && is_not_in_decreasing_order(&digits)
}

fn has_exact_pair(digits: &[u8]) -> bool {
	if digits.is_empty() {
		false
	} else {
		let mut digits_count = vec![(digits[0], 1)];
		for digit in &digits[1..] {
			let last_count = digits_count.last_mut().unwrap();
			if *digit == last_count.0 {
				last_count.1 += 1;
			} else {
				digits_count.push((*digit, 1));
			}
		}
		digits_count.iter().any(|count| count.1 == 2)
	}
}

fn password_meets_updated_criteria(n: u32) -> bool {
	let digits = get_digits(n);
	digits.len() == 6 && has_exact_pair(&digits) && is_not_in_decreasing_order(&digits)
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let range_bounds = lines
		.next()
		.ok_or("could not read first line")??
		.split('-')
		.take(2)
		.map(|component| component.parse::<u32>())
		.collect::<Result<Vec<u32>, std::num::ParseIntError>>()?;
	let range = range_bounds[0]..=range_bounds[1];
	let passwords_meeting_criteria = range
		.clone()
		.filter(|n| password_meets_criteria(*n))
		.count();
	println!(
		"passwords meeting criteria: {}",
		aoc_utils::output::highlight(passwords_meeting_criteria)
	);

	let passwords_meeting_updated_criteria = range
		.filter(|n| password_meets_updated_criteria(*n))
		.count();
	println!(
		"passwords meeting updated criteria: {}",
		aoc_utils::output::highlight(passwords_meeting_updated_criteria)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		get_digits, has_pair, is_not_in_decreasing_order, password_meets_updated_criteria,
	};

	#[test]
	fn test_get_digits() {
		assert_eq!(get_digits(0), vec![0]);
		assert_eq!(get_digits(9), vec![9]);
		assert_eq!(get_digits(980550), vec![9, 8, 0, 5, 5, 0]);
	}

	#[test]
	fn test_is_not_in_decreasing_order() {
		fn get_is_not_in_decreasing_order_for_n(n: u32) -> bool {
			let digits = get_digits(n);
			is_not_in_decreasing_order(&digits)
		}

		assert!(get_is_not_in_decreasing_order_for_n(123456));
		assert!(get_is_not_in_decreasing_order_for_n(234567));
		assert!(get_is_not_in_decreasing_order_for_n(234566));
		assert!(!get_is_not_in_decreasing_order_for_n(231566));
		assert!(!get_is_not_in_decreasing_order_for_n(234166));
	}

	#[test]
	fn test_has_pair() {
		fn get_has_pair_for_n(n: u32) -> bool {
			let digits = get_digits(n);
			has_pair(&digits)
		}

		assert!(get_has_pair_for_n(122));
		assert!(get_has_pair_for_n(13244));
		assert!(!get_has_pair_for_n(1324));
	}

	#[test]
	fn test_password_meets_updated_criteria() {
		assert!(password_meets_updated_criteria(112233));
		assert!(!password_meets_updated_criteria(123444));
		assert!(password_meets_updated_criteria(111122));
	}
}
