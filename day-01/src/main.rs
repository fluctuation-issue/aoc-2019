fn compute_required_fuel<F: Fn(u32) -> u32>(weights: &[u32], fuel_for_weight: F) -> u32 {
	weights.iter().copied().map(fuel_for_weight).sum::<u32>()
}

fn fuel_moving_mass(mut weight: u32) -> u32 {
	let mut result = 0;
	while weight > 5 {
		weight = weight / 3 - 2;
		result += weight;
	}
	result
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let weights = lines
		.map(|line| Ok(line?.parse::<u32>()?))
		.collect::<aoc_utils::Result<Vec<u32>>>()?;
	let naive_fuel = compute_required_fuel(&weights, |weight| weight / 3 - 2);
	println!("fuel needed: {}", aoc_utils::output::highlight(naive_fuel));

	let fuel = compute_required_fuel(&weights, fuel_moving_mass);
	println!(
		"fuel needed taking fuel into account: {}",
		aoc_utils::output::highlight(fuel)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::fuel_moving_mass;

	#[test]
	fn test_fuel_moving_mass() {
		assert_eq!(fuel_moving_mass(14), 2);
		assert_eq!(fuel_moving_mass(1969), 966);
		assert_eq!(fuel_moving_mass(100756), 50346);
	}
}
