use std::{
	cell::RefCell,
	collections::{
		HashMap,
		HashSet
	},
	rc::Rc
};

use serde::{
	Serialize,
	Deserialize
};

use crate::{
	date::Date,
	country::Country,
	jomini_import::RawSave,
	localization::LocalizationMap,
	species::Species,
	star::Star,
	world::World
};

pub type Shared<T> = Rc<RefCell<T>>;
pub type SharedMap<T> = HashMap<u32, Shared<T>>;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
	pub name: String,
	pub country_id: u32
}

#[derive(Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct CensusEntry {
	pub status: u8,
	pub count: u32,

	pub date: i32,
	pub world: u32,
	pub species: u32
}

pub type CensusSet = HashSet<Rc<CensusEntry>>;

#[derive(Debug, Serialize)]
pub struct Census {
	date: Date,
	players: Vec<Player>,
	worlds: SharedMap<World>,
	stars: SharedMap<Star>,
	species: SharedMap<Species>,
	countries: SharedMap<Country>,
	#[serde(skip)]
	entries: CensusSet,
	country_census_map: HashMap<u32, CensusSet>
}

impl Census {
	/**
	 * Initialize a Census from a Stellaris save file.
	 *
	 * @param [in] save RawSave deserialization of imported data
	 * @param [in] localization Translation unit for all RawSaveName objects
	 * @param [in] country_ids IDs of countries to be documented in 
	 */
	pub fn from_raw_save(
		save: &RawSave,
		localization: &LocalizationMap,
		country_ids: &HashSet<u32>
	) -> Self {
		let mut result = Self {
			date: save.date,
			players: save.init_players(),
			worlds: save.init_worlds(localization),
			stars: save.init_stars(localization),
			species: save.init_species(localization),
			countries: save.init_countries(localization),
			entries: save.init_entries(),
			country_census_map: HashMap::default()
		};

		// compile country_census_map

		result
	}
}