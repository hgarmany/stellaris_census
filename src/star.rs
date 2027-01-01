use std::collections::HashSet;

use serde::{
	Serialize,
	Deserialize
};

use crate::version::VersionedData;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Star {
	pub s_type: u8,
	pub stellaris_id: u32,
	pub planets: HashSet<u32>,

	pub name: String,
}

impl Star {
	pub fn from_save(
		name: String,
		stellaris_id: u32,
		planets: HashSet<u32>
	) -> Self
	{
		Self {
			s_type: 0,
			stellaris_id,
			planets,
			name,
		}
	}
}

impl VersionedData for Star {
	fn equals(&self, other: &Star) -> bool {
		self.s_type == other.s_type &&
		self.stellaris_id == other.stellaris_id &&
		self.planets == other.planets &&
		self.name == other.name
	}
}