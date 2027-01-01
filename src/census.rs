use std::{
	cell::RefCell,
	collections::{
		HashMap,
		HashSet
	},
	io,
	fs::File,
	path::PathBuf,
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
	 * Assign CensusEntry objects in entries to CensusSets
	 * for pre-approved country ID keys
	 */
	fn update_census_map(&mut self) {
		for (country_id, map) in self.country_census_map.iter_mut() {
			let Some(country) = self.countries.get(country_id) else {
				continue;
			};
			let country = country.borrow();

			// identify worlds to be included in this country's census
			let mut target_worlds = country.owned_worlds.clone();
			for (&world_id, world) in &self.worlds {
				if country.owned_systems.contains(&world.borrow().system) {
					target_worlds.insert(world_id);
				}
			}

			// push filtered entries
			map.extend(self.entries.iter()
				.filter(|entry| target_worlds.contains(&entry.world))
				.cloned()
			);
		}
	}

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
		let country_census_map = country_ids.iter()
			.map(|&key| (key, CensusSet::default())).collect();

		let mut result = Self {
			date: save.date,
			players: save.init_players(),
			worlds: save.init_worlds(localization),
			stars: save.init_stars(localization),
			species: save.init_species(localization),
			countries: save.init_countries(localization),
			entries: save.init_entries(),
			country_census_map
		};

		result.update_census_map();

		result
	}

	pub fn export(&self, out_path: &PathBuf) -> Result<(), io::Error> {
		let out_file = File::create(out_path)?;
		serde_json::to_writer_pretty(out_file, &self)?;

		Ok(())
	}

	pub fn print(&self) {
		println!("Date: {}", self.date.to_string());

		for player in self.players.iter() {
			let Some(country) = self.countries.get(&player.country_id) else {
				eprintln!("player {}: could not find a valid country with ID \
					{}", player.name, player.country_id);
				continue;
			};
			let country = country.borrow();

			// print player header
			println!("Player #{}: {}, {}",
				player.country_id, player.name, country.name);

			let Some(entries) =
				self.country_census_map.get(&player.country_id)
			else {
				eprintln!("Missing census entries");
				continue;
			};
			
			// NOTE: systems and planets print in a non-deterministic order

			for system_id in country.owned_systems.iter() {
				let Some(system) = self.stars.get(system_id) else {
					continue;
				};
				let system = system.borrow();

				let worlds: SharedMap<World> = self.worlds.iter()
					.filter(|(_, world)| world.borrow().system == *system_id)
					.map(|(k, v)| (k.clone(), Rc::clone(v)))
					.collect();
				if worlds.len() == 0 {
					continue;
				}

				// print system header
				println!("\t{}", system.name.to_uppercase());

				for (world_id, world) in worlds.iter() {
					let world = world.borrow();
					
					let date = Date::convert_epoch_time_to_date(
						world.founding_date);

					// print world header
					match date {
						Some(date) => println!("\t\t{}:\n\t\t{} (c. {})",
							world.name, world.class, date.to_string()),
						None => println!("\t\t{}:\n\t\t{}",
							world.name, world.class)
					};
					if world.owner != player.country_id {
						if let Some(country) = self.countries.get(&world.owner)
						{
							println!("\t\t{}", country.borrow().name);
						}
					}

					for entry in entries.iter()
						.filter(|entry| entry.world == *world_id)
					{
						let entry_date = Date::convert_epoch_time_to_date(
							entry.date).unwrap();
						let Some(species) =
							self.species.get(&entry.species)
						else {
							continue;
						};
						let species = species.borrow();

						// print pop count for species
						println!("\t\t\t({}) {}: {}",
							entry_date.to_string(), species.name, entry.count);
					}
				}
			}
		}
	}
}