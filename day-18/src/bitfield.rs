#[inline]
pub fn key_to_bitfield(key: char) -> u32 {
	1 << key_bitfield_index(key)
}

#[inline]
pub fn key_bitfield_index(key: char) -> u8 {
	key as u8 - b'a'
}

#[inline]
pub fn bit_for_key(bitfield: u32, key: char) -> bool {
	(bitfield >> key_bitfield_index(key)) & 1 == 1
}

#[derive(Default, Eq, PartialEq, Hash, Copy, Clone)]
pub struct DoorsOpened(u32);

impl DoorsOpened {
	pub fn from_opened_doors<I: std::iter::Iterator<Item = char>>(opened_doors: I) -> Self {
		let mut result = Self::default();
		for opened_door in opened_doors {
			result.set_opened(opened_door, true);
		}
		result
	}

	pub fn get_opened_doors(&self) -> Vec<char> {
		('a'..='z')
			.filter(|character| self.is_opened(*character))
			.collect()
	}

	pub fn get_closed_doors(&self) -> Vec<char> {
		('a'..='z')
			.filter(|character| !self.is_opened(*character))
			.collect()
	}

	pub fn get_flag(&self) -> u32 {
		self.0
	}

	pub fn is_empty(&self) -> bool {
		self.0 == 0
	}

	pub fn is_opened(&self, key: char) -> bool {
		bit_for_key(self.0, key)
	}

	pub fn set_opened(&mut self, key: char, opened: bool) {
		if opened {
			self.0 |= key_to_bitfield(key);
		} else {
			let mask = ((1 << 26) - 1) ^ key_to_bitfield(key);
			self.0 &= mask;
		}
	}
}
