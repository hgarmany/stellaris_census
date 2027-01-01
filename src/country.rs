use std::collections::HashSet;

use serde::{
	Serialize,
	Deserialize
};

use crate::version::VersionedData;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CountryType {
	Default,
	HiveMind,
	Machines
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Country {
	pub c_type: CountryType,
	pub capital: u32,
	pub founder_species: u32,
	pub built_species: u32,
	pub starting_system: u32,

	pub name: String,

	// transient properties
	pub owned_worlds: HashSet<u32>,
	pub owned_systems: HashSet<u32>,
	pub species: HashSet<u32>,
	
}

impl Country {
	pub fn new(
		name: String,
		c_type: CountryType,
		capital: Option<u32>,
		founder_species: Option<u32>,
		built_species: Option<u32>,
		starting_system: Option<u32>,
		owned_worlds: HashSet<u32>,
		owned_systems: HashSet<u32>,
		species: Option<HashSet<u32>>
	) -> Self
	{
		Self {
			c_type,
			capital: capital.unwrap_or(u32::MAX),
			founder_species: founder_species.unwrap_or(u32::MAX),
			built_species: built_species.unwrap_or(u32::MAX),
			starting_system: starting_system.unwrap_or(u32::MAX),
			name,
			owned_worlds,
			owned_systems,
			species: species.unwrap_or_default(),
		}
	}
}

impl VersionedData for Country {
	fn equals(&self, other: &Country) -> bool {
		self.c_type == other.c_type &&
		self.capital == other.capital &&
		self.founder_species == other.founder_species &&
		self.built_species == other.built_species &&
		self.starting_system == other.starting_system &&
		self.name == other.name
	}

	fn update_transient(&mut self, other: &Country) {
		self.owned_worlds.clone_from(&other.owned_worlds);
		self.owned_systems.clone_from(&other.owned_systems);
		self.species.clone_from(&other.species);
	}
}