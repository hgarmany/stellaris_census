use serde::{
	Serialize,
	Deserialize
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Species {
	pub s_type: u8,
	pub stellaris_id: u32,
	pub parent: u32,
	pub homeworld: u32,

	pub last_update: i32, // # days after/before Stellaris epoch

	pub name: String,
	pub notes: Option<String>,
	
}

impl Species {
	pub fn from_save(
		name: String,
		stellaris_id: u32,
		parent: u32,
		homeworld: u32,
		last_update: i32
	) -> Self
	{
		Self {
			s_type: 0,
			stellaris_id,
			parent,
			homeworld,
			last_update,
			name,
			notes: None,
		}
	}

	pub fn equals(&self, other: &Species) -> bool {
		self.s_type == other.s_type &&
		self.stellaris_id == other.stellaris_id &&
		self.parent == other.parent &&
		self.homeworld == other.homeworld &&
		self.name == other.name
	}
}