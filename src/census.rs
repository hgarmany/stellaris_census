use std::{
	collections::{
		HashMap,
		HashSet,
		hash_map::Entry
	},
	io::{
		self,
		BufRead,
		BufReader
	},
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
	version::{
		VersionHistory,
		VMap
	},
	world::World
};

/**
 * Generic handler for updating a map with data from another.
 * 
 * @param [in, out] target Map receiving new data
 * @param [in] other Map donating its data to the target
 * @param collision_func A function for handling key collisions by entry
 */
fn update_map<T, F>(
	target: &mut HashMap<u32, T>,
	other: HashMap<u32, T>,
	collision_func: F
)
where
	F: Fn(&mut T, T)
{
	for (key, other_entry) in other {
		match target.entry(key) {
			Entry::Vacant(entry) => {
				// target receives copies of all entries it has no key for
				entry.insert(other_entry);
			},
			Entry::Occupied(mut entry) => {
				// pass a function to handle a key collision
				collision_func(entry.get_mut(), other_entry);
			}
		}
	}
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Player {
	pub name: String,
	pub country_id: u32
}

#[derive(Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct CensusEntry {
	pub status: u8,
	pub count: u32,

	pub date: i32,
	pub world: u32,
	pub species: u32
}

pub type CensusSet = HashSet<Rc<CensusEntry>>;

#[derive(Default, Serialize, Deserialize)]
pub struct Census {
	date: Date,
	players: Vec<Player>,
	worlds: VMap<World>,
	stars: VMap<Star>,
	species: VMap<Species>,
	countries: VMap<Country>,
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
			let country = country.current();

			// identify worlds to be included in this country's census
			let mut target_worlds = country.owned_worlds.clone();
			for (&world_id, world) in &self.worlds {
				if country.owned_systems.contains(&world.current().system) {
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
	 * @returns The new Census object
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

	/**
	 * Combine two Census objects into one.
	 *
	 * @param [in] other Census to be merged onto this one
	 */
	pub fn merge(&mut self, mut other: Census) {
		self.players.append(&mut other.players);
		self.players.sort_unstable();
		self.players.dedup();

		// import updates to persistent Census subjects, integrating into
		// subject versioning
		update_map(&mut self.worlds, other.worlds, VersionHistory::join);
		update_map(&mut self.stars, other.stars, VersionHistory::join);
		update_map(&mut self.species, other.species, VersionHistory::join);
		update_map(&mut self.countries, other.countries, VersionHistory::join);

		// import census entries
		let limit_entry_date = |target: &mut CensusSet, other: CensusSet| {
			target.extend(other);
		};

		update_map(
			&mut self.country_census_map,
			other.country_census_map,
			limit_entry_date
		);

		self.date = other.date;
		self.entries = other.entries;
	}

	/**
	 * Deserialize the contents of a file into complete Census data.
	 * 
	 * @param [in] in_path Path of the file to be read from
	 * @returns The new Census object, or an I/O error
	 */
	pub fn import(in_path: &PathBuf) -> Result<Self, io::Error> {
		let in_file = File::open(in_path)?;

		const ZSTD_MAGIC_NUMS: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];
		let mut reader = BufReader::new(in_file);

		if reader.fill_buf()?.starts_with(&ZSTD_MAGIC_NUMS) {
			let decoder = zstd::stream::Decoder::new(reader)?;
			rmp_serde::from_read(decoder)
				.map_err(io::Error::other)
		} else {
			serde_json::from_reader(reader)
				.map_err(io::Error::other)
		}
		
	}

	/**
	 * Export a compressed, machine-readable serialization of the Census data.
	 * 
	 * @param [in] out_path Path of the file to be written to
	 * @returns Any I/O error that may occur during export
	 */
	pub fn export(&self, out_path: &PathBuf) -> Result<(), io::Error> {
		let out_file = File::create(out_path)?;
		let mut encoder = zstd::stream::Encoder::new(out_file, 10)?;

		rmp_serde::encode::write(&mut encoder, &self)
			.map_err(io::Error::other)?;

		encoder.finish()?;

		Ok(())
	}

	/**
	 * Export a human-readable serialization of the Census data.
	 * 
	 * @param [in] out_path Path of the file to be written to
	 * @returns Any I/O error that may occur during export
	 */
	pub fn export_json(&self, out_path: &PathBuf) -> Result<(), io::Error> {
		let out_file = File::create(out_path)?;
		serde_json::to_writer_pretty(out_file, &self)?;

		Ok(())
	}

	/**
	 * Print to the command line the country-mapped pop counts in the census.
	 */
	pub fn print(&self) {
		let mut print_date = true;

		for player in self.players.iter() {
			let Some(country) = self.countries.get(&player.country_id) else {
				eprintln!("player {}: could not find a valid country with ID \
					{}", player.name, player.country_id);
				continue;
			};
			let country = country.current();

			if print_date {
				println!("Date: {}", self.date.to_string());
				print_date = false;
			}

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
				let system = system.current();

				let worlds: VMap<World> = self.worlds.iter()
					.filter(|(_, world)| world.current().system == *system_id)
					.map(|(k, v)| (k.clone(), v.clone()))
					.collect();
				if worlds.len() == 0 {
					continue;
				}

				// print system header
				println!("\t{}", system.name.to_uppercase());

				for (world_id, world) in worlds.iter() {
					let world = world.current();
					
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
							println!("\t\t{}", country.current().name);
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
						let species = species.current();

						// print pop count for species
						println!("\t\t\t({}) {}: {}",
							entry_date.to_string(), species.name, entry.count);
					}
				}
			}
		}
	}
}