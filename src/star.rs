use std::collections::HashSet;

use serde::{
	Serialize,
	Deserialize
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Star {
	pub s_type: u8,
	pub stellaris_id: u32,
	pub planets: HashSet<u32>,

	pub last_update: i32, // # days after/before Stellaris epoch

	pub name: String,
}

impl Star {
	pub fn from_save(
		name: String,
		stellaris_id: u32,
		planets: HashSet<u32>,
		last_update: i32
	) -> Self
	{
		Self {
			s_type: 0,
			stellaris_id,
			planets,
			last_update,
			name,
		}
	}

	pub fn equals(&self, other: &Star) -> bool {
		self.s_type == other.s_type &&
		self.stellaris_id == other.stellaris_id &&
		self.planets == other.planets &&
		self.name == other.name
	}
}