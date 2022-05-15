struct Layer(Vec<u8>);

struct Image {
	width: usize,
	height: usize,
	layers: Vec<Layer>,
}

impl Image {
	fn new(width: usize, height: usize, pixels: &str) -> Result<Self, &str> {
		let layer_size = width * height;
		assert!(pixels.len() % layer_size == 0);

		let mut current_layer = Layer(vec![]);
		let mut layers = Vec::new();

		for pixel in pixels
			.chars()
			.filter_map(|character| character.to_digit(10))
		{
			current_layer.0.push(pixel as u8);
			if current_layer.0.len() == layer_size {
				layers.push(current_layer);
				current_layer = Layer(vec![]);
			}
		}

		Ok(Self {
			width,
			height,
			layers,
		})
	}
}

impl std::fmt::Display for Image {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			for x in 0..self.width {
				let is_black = self
					.layers
					.iter()
					.map(|layer| layer.0[x + y * self.width])
					.find(|pixel| pixel < &2)
					== Some(0);
				write!(f, "{}", if is_black { ' ' } else { '#' })?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

fn main() -> aoc_utils::Result {
	let pixels = aoc_utils::input::read_lines()?
		.next()
		.ok_or("could not read first line")??;
	let image = Image::new(25, 6, &pixels)?;
	let layer_containing_fewest_zeros = image
		.layers
		.iter()
		.min_by_key(|layer| layer.0.iter().filter(|pixel| *pixel == &0).count())
		.expect("could not find layer with fewest 0 digits");
	let (ones, twos) =
		layer_containing_fewest_zeros
			.0
			.iter()
			.fold((0, 0), |acc, pixel| match pixel {
				1 => (acc.0 + 1, acc.1),
				2 => (acc.0, acc.1 + 1),
				_ => acc,
			});
	println!(
		"number of 1 multiplied by number of 2 in layer with fewest 0: {}",
		aoc_utils::output::highlight(ones * twos)
	);

	println!("\n{}", image);
	Ok(())
}
