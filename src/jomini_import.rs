use std::{
	cell::RefCell,
	collections::{
		HashMap,
		HashSet
	},
	io::{
		Seek,
		SeekFrom
	},
	fmt,
	fs::File,
	path::PathBuf,
	rc::Rc
};

use jomini::{
	JominiDeserialize,
	text::de::from_utf8_reader,
};

use serde::{
	de::{
		self,
		MapAccess,
		Visitor
	},
	Deserialize,
	Deserializer
};

use zip::ZipArchive;

use crate::{
	census::SharedMap,
	date::Date,
	error::SaveReadError,
	localization::LocalizationMap,
	world::{
		World,
		WorldType
	}
};

type U32Map<T> = HashMap<u32, T>;

#[derive(Debug)]
pub struct RawSaveOptional<T>(pub Option<T>);

impl<T> RawSaveOptional<T> {
	pub fn as_ref(&self) -> Option<&T> {
		self.0.as_ref()
	}
}

impl<'de, T> Deserialize<'de> for RawSaveOptional<T>
where
	T: Deserialize<'de>
{
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>
	{
		struct RawSaveOptionalVisitor<T>(std::marker::PhantomData<T>);

		impl<'de, T> Visitor<'de> for RawSaveOptionalVisitor<T>
		where
			T: Deserialize<'de>
		{
			type Value = RawSaveOptional<T>;

			fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result
			{
				formatter.write_str("a Clausewitz object or none")
			}

			fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
			where
				E: de::Error
			{
				if value == "none" {
					Ok(RawSaveOptional(None))
				} else {
					Err(E::custom(format!("unexpected sentinel: {value}")))
				}
			}

			fn visit_map<M>(self, map: M) -> Result<Self::Value, M::Error>
			where
				M: MapAccess<'de>
			{
				let map_de = de::value::MapAccessDeserializer::new(map);
				T::deserialize(map_de)
					.map(|value| RawSaveOptional(Some(value)))
			}
			
			fn visit_seq<S>(self, mut seq: S) -> Result<Self::Value, S::Error>
			where
				S: de::SeqAccess<'de>
			{
				if seq.next_element::<de::IgnoredAny>()?.is_some() {
					return Err(de::Error::invalid_type(
						de::Unexpected::Seq,
						&self,
					));
				}

				Ok(RawSaveOptional(None))
			}

			fn visit_unit<E>(self) -> Result<Self::Value, E>
			where
				E: de::Error
			{
				Ok(RawSaveOptional(None))
			}
		}

		deserializer.deserialize_any(
			RawSaveOptionalVisitor(std::marker::PhantomData)
		)
	}
}


// deserialization of country fleet managers to simple u32 lists

#[derive(Debug, JominiDeserialize)]
struct RawSaveFleetWrapper {
	fleet: u32
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveFleetManager {
	owned_fleets: Option<Vec<RawSaveFleetWrapper>>
}

fn deserialize_fleet_ids<'de, D>(deserializer: D)
	-> Result<HashSet<u32>, D::Error>
where
	D: Deserializer<'de>
{
	let manager = RawSaveOptional::<RawSaveFleetManager>
		::deserialize(deserializer)?;

	Ok(manager
		.0
		.and_then(|manager| manager.owned_fleets)
		.unwrap_or_default()
		.into_iter()
		.map(|entry| entry.fleet)
		.collect())
}


// deserialization of planet references to simple u32

#[derive(JominiDeserialize)]
struct RawSavePlanetShort {
	reference: Option<u32>
}

fn deserialize_planet_reference<'de, D>(deserializer: D)
	-> Result<Option<u32>, D::Error>
where
	D: Deserializer<'de>
{
	let planet = RawSaveOptional::<RawSavePlanetShort>
		::deserialize(deserializer)?;

	Ok(planet.0.and_then(|planet| planet.reference))
}

// deserialization of planet list

#[derive(Debug, JominiDeserialize)]
struct RawCoordinate {
	origin: Option<u32>
}

fn deserialize_coordinate_origin<'de, D>(deserializer: D)
	-> Result<Option<u32>, D::Error>
where
	D: Deserializer<'de>
{
	let coordinate = RawSaveOptional::<RawCoordinate>
		::deserialize(deserializer)?;

	Ok(coordinate.0.and_then(|coordinate| coordinate.origin))
}

#[derive(Debug, JominiDeserialize)]
struct RawSavePlanets {
	#[jomini(default)]
	planet: U32Map<RawSaveOptional<RawSavePlanet>>
}

fn deserialize_planets<'de, D>(deserializer: D)
	-> Result<U32Map<RawSavePlanet>, D::Error>
where
	D: Deserializer<'de>
{
	let planets = RawSaveOptional::<RawSavePlanets>
		::deserialize(deserializer)?;

	Ok(planets.0
		.map(|planets| planets.planet)
		.unwrap_or_default()
		.into_iter()
		.filter_map(|(id, planet)| {
			planet.0.map(|planet| (id, planet))
		})
		.collect())
}

// deserialization of colony list

fn deserialize_species_information<'de, D>(deserializer: D)
	-> Result<U32Map<u32>, D::Error>
where
	D: Deserializer<'de>
{
	let wrapped = RawSaveOptional::<U32Map<RawSaveSpeciesCount>>
		::deserialize(deserializer)?;

	Ok(wrapped
		.0
		.unwrap_or_default()
		.into_iter()
		.map(|(species_id, count)| (species_id, count.num_pops))
		.collect())
}

// deserialization of station list

#[derive(Debug, JominiDeserialize)]
struct RawSaveFleetCombat {
	coordinate: Option<RawCoordinate>
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveFleetProperties {
	station: Option<bool>
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveFleet {
	combat: Option<RawSaveFleetCombat>,
	properties: Option<RawSaveFleetProperties>
}

fn deserialize_station_system_map<'de, D>(deserializer: D)
	-> Result<U32Map<u32>, D::Error>
where
	D: Deserializer<'de>
{
	let fleets = U32Map::<RawSaveOptional<RawSaveFleet>>
		::deserialize(deserializer)?;

	Ok(fleets
		.into_iter()
		.filter_map(|(fleet_id, optional_fleet)| {
			let fleet = optional_fleet.0?;

			if fleet.properties.as_ref()?.station != Some(true) {
				return None;
			}

			let system_id = fleet.combat
				.as_ref()?
				.coordinate
				.as_ref()?
				.origin?;

			Some((fleet_id, system_id))
		})
		.collect())
}



#[derive(Debug, JominiDeserialize)]
struct RawSavePlayer {
	name: Option<String>,
	country: Option<u32>
}

#[derive(Debug, JominiDeserialize)]
pub struct RawSaveNameVariable {
	pub key: String,
	pub value: RawSaveName
}

#[derive(Debug, JominiDeserialize)]
pub struct RawSaveName {
	pub key: String,
	pub variables: Option<Vec<RawSaveNameVariable>>,
	pub literal: Option<bool>
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveSpecies {
	base_ref: Option<u32>,
	name: Option<RawSaveName>,
	#[jomini(default, deserialize_with = "deserialize_planet_reference")]
	home_planet: Option<u32>,
	sapient: Option<bool>
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveCountry {
	name: Option<RawSaveName>,
	capital: Option<u32>,
	founder_species_ref: Option<u32>,
	built_species_ref: Option<u32>,
	starting_system: Option<u32>,
	owned_planets: Option<HashSet<u32>>,
	#[jomini(alias = "type")]
	country_type: Option<String>,
	preftl_age: Option<String>,
	#[jomini(
		alias = "fleets_manager",
		default,
		deserialize_with = "deserialize_fleet_ids"
	)]
	fleets: HashSet<u32>,
	owned_species_ref: Option<HashSet<u32>>
}

#[derive(Debug, JominiDeserialize)]
struct RawPlanetFlags {
	habitat: Option<u32>,
	megastructure: Option<u32>,
	pre_ftl_default: Option<u32>,
	pre_sapient_planet: Option<u32>
}

#[derive(Debug, JominiDeserialize)]
struct RawSavePlanet {
	colony: Option<u32>,
	#[jomini(alias = "planet_class")]
	class: String,
	colonize_date: Option<Date>,
	#[jomini(
		alias = "coordinate",
		default,
		deserialize_with = "deserialize_coordinate_origin"
	)]
	system: Option<u32>,
	name: Option<RawSaveName>,
	owner: Option<u32>,
	controller: Option<u32>,
	flags: Option<RawPlanetFlags>
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveSpeciesCount {
	num_pops: u32
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveColony {
	colonizing_species: Option<u32>,
	species_refs: Option<HashSet<u32>>,
	#[jomini(default, deserialize_with = "deserialize_species_information")]
	species_information: U32Map<u32>,
	#[jomini(
		alias = "carrier",
		default,
		deserialize_with = "deserialize_planet_reference"
	)]
	planet: Option<u32>,
}

#[derive(Debug, JominiDeserialize)]
struct RawSaveSystem {
	name: Option<RawSaveName>,
	colonies: Option<HashSet<u32>>,
}

#[derive(Debug, JominiDeserialize)]
pub struct RawSave {
	date: Date,
	mods: Vec<String>,
	#[jomini(alias = "player")]
	players: Vec<RawSavePlayer>,
	#[jomini(alias = "species_db")]
	species: U32Map<RawSaveSpecies>,
	#[jomini(alias = "country")]
	countries: U32Map<RawSaveOptional<RawSaveCountry>>,
	#[jomini(default, deserialize_with = "deserialize_planets")]
	planets: U32Map<RawSavePlanet>,
	#[jomini(alias = "colony")]
	colonies: U32Map<RawSaveColony>,
	#[jomini(alias = "galactic_object")]
	stars: U32Map<RawSaveSystem>,
	#[jomini(
		alias = "fleet",
		default,
		deserialize_with = "deserialize_station_system_map"
	)]
	station_system_map: U32Map<u32>
}

struct Player {
	name: String,
	country_id: u32
}

impl RawSave {
	pub fn import(path: &PathBuf) -> Result<RawSave, SaveReadError> {
		let mut file = File::open(path)
			.map_err(|source| SaveReadError::new(path, "open", source))?;

		if let Ok(mut archive) = ZipArchive::new(&file) {
			let gamestate = archive.by_name("gamestate")
				.map_err(|source| SaveReadError::new(
					path, "find gamestate at", source))?;

			from_utf8_reader(gamestate)
				.map_err(|source| SaveReadError::new(path, "parse", source))
		} else {
			file.seek(SeekFrom::Start(0))
				.map_err(|source| SaveReadError::new(path, "rewind", source))?;
			from_utf8_reader(&file)
				.map_err(|source| SaveReadError::new(path, "parse", source))
		}
	}

	pub fn init_players(&self) -> Vec<Player> {
		self.players.iter().filter_map(|player| {
			Some(Player {
				name: player.name.clone().unwrap_or(String::from("Player")),
				country_id: player.country?
			})
		}).collect()
	}

	pub fn init_worlds(&self, localization: &LocalizationMap)
		-> SharedMap<World>
	{
		let date = Date::convert_date_to_epoch_time(&self.date);

		let worlds: SharedMap<World> = self.colonies.iter()
			.filter_map(|(world_id, world)| {
				let planet_id = world.planet?;
				let planet = self.planets.get(&planet_id)?;

				let star_id = planet.system?;

				let name = planet.name.as_ref()
					.map(|name| localization.resolve_name(name))
					.unwrap_or(String::from("Unnamed World"));

				let founding_date = match planet.colonize_date.as_ref() {
					Some(date) => Date::convert_date_to_epoch_time(date),
					None => i32::MAX
				};

				let class = localization.lookup(&planet.class)
					.unwrap_or(planet.class.clone());

				let mut flags = WorldType::default();

				if let Some(raw_flags) = planet.flags.as_ref() {
					if raw_flags.pre_ftl_default.unwrap_or_default() != 0 {
						flags.insert(WorldType::PRE_FTL);
					}
					if raw_flags.pre_sapient_planet.unwrap_or_default() != 0 {
						flags.insert(WorldType::PRE_SAPIENT);
					}
					if raw_flags.megastructure.unwrap_or_default() != 0 {
						flags.insert(WorldType::MEGASTRUCTURE);
					}
					if raw_flags.habitat.unwrap_or_default() != 0 {
						flags.insert(WorldType::HABITAT);
					}
				}

				if ["city", "hive", "machine"].iter()
					.any(|class| planet.class.contains(class)) {
					flags.insert(WorldType::ECUMENOPOLIS);
				}

				if planet.controller != planet.owner {
					flags.insert(WorldType::OCCUPIED);
				}

				if world.colonizing_species.is_some() {
					flags.insert(WorldType::IN_PROGRESS);
				}
				
				Some((
					*world_id,
					Rc::new(RefCell::new(World::from_save(
						name,
						*world_id,
						star_id,
						planet.owner,
						planet.controller,
						founding_date,
						date,
						class,
						flags
					)))	
				))
			}).collect();
		
		worlds
	}
}