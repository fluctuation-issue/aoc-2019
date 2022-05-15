use std::collections::HashMap;

#[derive(Default, Copy, Clone, Debug)]
struct Vector3 {
	x: i32,
	y: i32,
	z: i32,
}

impl std::ops::AddAssign for Vector3 {
	fn add_assign(&mut self, other: Self) {
		self.x += other.x;
		self.y += other.y;
		self.z += other.z;
	}
}

impl std::ops::Add for Vector3 {
	type Output = Self;
	fn add(self, other: Self) -> Self::Output {
		Self {
			x: self.x + other.x,
			y: self.y + other.y,
			z: self.z + other.z,
		}
	}
}

impl std::iter::Sum for Vector3 {
	fn sum<I: std::iter::Iterator<Item = Self>>(iterator: I) -> Self {
		iterator.fold(Self::default(), |acc, current| acc + current)
	}
}

impl std::fmt::Display for Vector3 {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "<x={}, y={}, z={}>", self.x, self.y, self.z)
	}
}

#[derive(Copy, Clone, Debug)]
struct Moon {
	position: Vector3,
	velocity: Vector3,
}

impl Moon {
	fn potential_energy(&self) -> i32 {
		self.position.x.abs() + self.position.y.abs() + self.position.z.abs()
	}

	fn kinetic_energy(&self) -> i32 {
		self.velocity.x.abs() + self.velocity.y.abs() + self.velocity.z.abs()
	}

	fn energy(&self) -> i32 {
		self.potential_energy() * self.kinetic_energy()
	}
}

impl std::fmt::Display for Moon {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "pos={}, vel={}", self.position, self.velocity)
	}
}

#[derive(Debug)]
enum ParseVector3Error {
	ComponentMissing(String),
	BracketPrefixMissing,
	BracketSuffixMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseVector3Error {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::ComponentMissing(component) => write!(f, "value for `{}` is missing", component),
			Self::BracketPrefixMissing => write!(f, "must be prefixed with `<`"),
			Self::BracketSuffixMissing => write!(f, "must be suffixed with `>`"),
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseVector3Error {}

impl std::str::FromStr for Vector3 {
	type Err = ParseVector3Error;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let string = string
			.trim()
			.strip_prefix('<')
			.ok_or(Self::Err::BracketPrefixMissing)?
			.strip_suffix('>')
			.ok_or(Self::Err::BracketSuffixMissing)?
			.trim();
		let components = aoc_utils::parse::get_non_empty_splitted_trimmed(string, ",")
			.filter_map(|component| {
				let pairs = aoc_utils::parse::get_non_empty_splitted_trimmed(component, "=")
					.take(2)
					.collect::<Vec<_>>();
				if pairs.len() < 2 {
					None
				} else {
					let result = pairs[1].parse::<i32>().map(|value| (pairs[0], value));
					Some(result)
				}
			})
			.collect::<Result<Vec<(&str, i32)>, std::num::ParseIntError>>()
			.map_err(Self::Err::ParseInt)?
			.into_iter()
			.collect::<HashMap<_, _>>();

		let x = *components
			.get("x")
			.ok_or_else(|| Self::Err::ComponentMissing(String::from("x")))?;
		let y = *components
			.get("y")
			.ok_or_else(|| Self::Err::ComponentMissing(String::from("y")))?;
		let z = *components
			.get("z")
			.ok_or_else(|| Self::Err::ComponentMissing(String::from("z")))?;

		Ok(Self { x, y, z })
	}
}

fn simulate_moons_motion(moons: &mut [Moon]) {
	apply_gravity(moons);
	apply_velocity(moons);
}

fn apply_gravity(moons: &mut [Moon]) {
	let mut velocity_changes = Vec::new();
	for (moon_index, moon) in moons.iter().enumerate() {
		let other_moons = moons[0..moon_index]
			.iter()
			.chain(moons[moon_index + 1..].iter());
		let gravity_fields = other_moons.map(|other| Vector3 {
			x: (other.position.x - moon.position.x).signum(),
			y: (other.position.y - moon.position.y).signum(),
			z: (other.position.z - moon.position.z).signum(),
		});
		let gravity_field = gravity_fields.sum::<Vector3>();
		velocity_changes.push(gravity_field);
	}
	for (moon, velocity_change) in moons.iter_mut().zip(velocity_changes) {
		moon.velocity += velocity_change;
	}
}

fn apply_velocity(moons: &mut [Moon]) {
	for moon in moons.iter_mut() {
		moon.position += moon.velocity;
	}
}

fn system_energy(moons: &[Moon]) -> i32 {
	moons.iter().map(|moon| moon.energy()).sum::<i32>()
}

fn simulate_moons_n_motions(moons: &[Moon], n: usize) -> Vec<Moon> {
	let mut moons = moons.iter().copied().collect::<Vec<Moon>>();
	for _ in 0..n {
		simulate_moons_motion(&mut moons);
	}
	moons
}

fn identify_moons_period(moons: &[Moon]) -> usize {
	let x_period = identify_moons_period_on_dimension(moons, |vector| vector.x);
	let y_period = identify_moons_period_on_dimension(moons, |vector| vector.y);
	let z_period = identify_moons_period_on_dimension(moons, |vector| vector.z);
	lcm(&[x_period, y_period, z_period])
}

fn identify_moons_period_on_dimension<E: Fn(&Vector3) -> i32>(
	moons: &[Moon],
	dimension_extractor: E,
) -> usize {
	let mut positions = moons
		.iter()
		.map(|moon| dimension_extractor(&moon.position))
		.collect::<Vec<i32>>();
	let mut velocities = moons
		.iter()
		.map(|moon| dimension_extractor(&moon.velocity))
		.collect::<Vec<i32>>();
	let initial_state = (positions.clone(), velocities.clone());
	let mut cycle_length = 1;
	update_moon_position(&mut positions, &mut velocities);
	while (positions.clone(), velocities.clone()) != initial_state {
		cycle_length += 1;
		update_moon_position(&mut positions, &mut velocities);
	}
	cycle_length
}

fn update_moon_position(positions: &mut [i32], velocities: &mut [i32]) {
	update_velocities(positions, velocities);
	update_positions(positions, velocities);
}

fn update_velocities(positions: &[i32], velocities: &mut [i32]) {
	let mut velocity_changes = Vec::with_capacity(velocities.len());
	for (position_index, position) in positions.iter().enumerate() {
		let other_positions = positions[..position_index]
			.iter()
			.chain(positions[position_index + 1..].iter());
		let gravity_fields =
			other_positions.map(|other_position| (other_position - position).signum());
		let gravity_field = gravity_fields.sum::<i32>();
		velocity_changes.push(gravity_field);
	}
	for (velocity, change) in velocities.iter_mut().zip(velocity_changes) {
		*velocity += change;
	}
}

fn update_positions(positions: &mut [i32], velocities: &[i32]) {
	for (position, velocity) in positions.iter_mut().zip(velocities) {
		*position += velocity;
	}
}

fn primes_composition(mut n: usize) -> Vec<usize> {
	match n {
		0 => vec![],
		1 => vec![1],
		2 => vec![1, 2],
		3 => vec![1, 3],
		_ => {
			let mut result = vec![1];
			while n % 2 == 0 {
				n /= 2;
				result.push(2);
			}
			let mut current = 3;
			while n > 1 {
				while n % current == 0 {
					n /= current;
					result.push(current);
				}
				current += 2;
			}
			result
		}
	}
}

fn lcm(items: &[usize]) -> usize {
	let prime_compositions = items.iter().map(|item| {
		primes_composition(*item)
			.into_iter()
			.fold(HashMap::new(), |mut acc, current| {
				match acc.get_mut(&current) {
					Some(prime_count) => *prime_count += 1,
					None => {
						acc.insert(current, 1);
					}
				}
				acc
			})
	});
	let mut lcm_prime_composition = HashMap::new();
	for prime_composition in prime_compositions {
		for (prime, count) in prime_composition {
			match lcm_prime_composition.get_mut(&prime) {
				Some(prime_count) => *prime_count = std::cmp::max(*prime_count, count),
				None => {
					lcm_prime_composition.insert(prime, count);
				}
			}
		}
	}
	lcm_prime_composition
		.iter()
		.fold(1, |acc, (prime, count)| acc * prime.pow(*count))
}

fn main() -> aoc_utils::Result {
	let positions: Vec<Vector3> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let moons = positions
		.into_iter()
		.map(|position| Moon {
			position,
			velocity: Vector3::default(),
		})
		.collect::<Vec<Moon>>();

	let moons_after_thousand_steps = simulate_moons_n_motions(&moons, 1000);
	let total_system_energy = system_energy(&moons_after_thousand_steps);
	println!(
		"total system enery: {}",
		aoc_utils::output::highlight(total_system_energy)
	);

	let moons_period = identify_moons_period(&moons);
	println!(
		"moons period: {}",
		aoc_utils::output::highlight(moons_period)
	);

	Ok(())
}
