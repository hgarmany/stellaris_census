use bitflags::bitflags;
use serde::{
	Serialize,
	Deserialize
};

bitflags! {
	#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Serialize, Deserialize)]
	pub struct WorldType: u8 {
		const PRE_FTL		= 0b00000001;
		const PRE_SAPIENT	= 0b00000010;
		const ECUMENOPOLIS	= 0b00000100;
		const MEGASTRUCTURE	= 0b00001000;
		const HABITAT		= 0b00010000;
		const OCCUPIED		= 0b00100000;
		const IN_PROGRESS	= 0b01000000;
	}
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct World {
	pub w_type: WorldType,
	pub stellaris_id: u32,
	pub system: u32,
	pub owner: u32,
	pub controller: u32,

	pub founding_date: i32, // # days after/before Stellaris epoch
	pub last_update: i32, // # days after/before Stellaris epoch

	pub name: String,
	pub class: String,
	pub notes: String,
}

impl World {
	pub fn from_save(
		name: String,
		stellaris_id: u32,
		system: u32,
		owner: Option<u32>,
		controller: Option<u32>,
		founding_date: i32,
		last_update: i32,
		class: String,
		w_type: WorldType
	) -> Self
	{
		Self {
			w_type,
			stellaris_id,
			system,
			owner: owner.unwrap_or(u32::MAX),
			controller: controller.unwrap_or(u32::MAX),
			founding_date,
			last_update,
			name,
			class,
			notes: String::new(),
		}
	}

	pub fn equals(&self, other: &World) -> bool {
		self.w_type == other.w_type &&
		self.stellaris_id == other.stellaris_id &&
		self.system == other.system &&
		self.owner == other.owner &&
		self.controller == other.controller &&
		self.founding_date == other.founding_date &&
		self.name == other.name &&
		self.class == other.class
	}
}