use serde::{
	Serialize,
	Deserialize
};

use crate::version::VersionedData;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Species {
	pub s_type: u8,
	pub stellaris_id: u32,
	pub parent: u32,
	pub homeworld: u32,

	pub name: String,
	pub notes: Option<String>,
	
}

impl Species {
	pub fn from_save(
		name: String,
		stellaris_id: u32,
		parent: Option<u32>,
		homeworld: Option<u32>
	) -> Self
	{
		Self {
			s_type: 0,
			stellaris_id,
			parent: parent.unwrap_or(u32::MAX),
			homeworld: homeworld.unwrap_or(u32::MAX),
			name,
			notes: None,
		}
	}
}

impl VersionedData for Species {
	fn equals(&self, other: &Species) -> bool {
		self.s_type == other.s_type &&
		self.stellaris_id == other.stellaris_id &&
		self.parent == other.parent &&
		self.homeworld == other.homeworld &&
		self.name == other.name
	}
}