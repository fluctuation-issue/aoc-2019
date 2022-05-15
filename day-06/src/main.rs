use std::collections::{HashMap, HashSet};

fn find_orbits(all_orbits: &HashMap<String, String>, mut planet: String) -> Vec<String> {
	let mut result = Vec::new();
	while all_orbits.contains_key(&planet) {
		planet = all_orbits.get(&planet).unwrap().clone();
		if result.contains(&planet) {
			break;
		}
		result.push(planet.clone());
	}
	result
}

fn main() -> aoc_utils::Result {
	let mut planets = HashSet::new();
	let mut all_orbits = HashMap::new();

	let lines = aoc_utils::input::read_lines()?;
	for line in lines {
		let line = line?;
		if line.is_empty() {
			continue;
		}
		let masses = line.split(')').map(String::from).collect::<Vec<_>>();
		assert_eq!(masses.len(), 2);

		planets.insert(masses[0].clone());
		planets.insert(masses[1].clone());
		all_orbits.insert(masses[1].clone(), masses[0].clone());
	}

	let mut orbits_count = 0;
	for planet in planets {
		let orbits = find_orbits(&all_orbits, planet.clone());
		orbits_count += orbits.len();
	}
	println!(
		"total indirect and direct orbits: {}",
		aoc_utils::output::highlight(orbits_count)
	);

	let you = find_orbits(&all_orbits, String::from("YOU"));
	let santa = find_orbits(&all_orbits, String::from("SAN"));

	let (most_common_parent_index, most_common_parent) = santa
		.iter()
		.enumerate()
		.find(|(_, santa_parent)| you.contains(santa_parent))
		.unwrap();
	let orbit_changes_required = most_common_parent_index
		+ you
			.iter()
			.position(|planet| planet == most_common_parent)
			.unwrap();
	println!(
		"orbit changes required to go to santa parent planet: {}",
		aoc_utils::output::highlight(orbit_changes_required)
	);

	Ok(())
}
