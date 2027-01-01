use std::collections::HashSet;

use serde::{
	Serialize,
	Deserialize
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Country {
	pub c_type: u8,
	pub capital: u32,
	pub founder_species: u32,
	pub built_species: u32,
	pub starting_system: u32,

	pub name: String,

	// transient properties
	pub last_update: i32, // # days after/before Stellaris epoch
	pub owned_worlds: HashSet<u32>,
	pub owned_systems: HashSet<u32>,
	pub species: HashSet<u32>,
	
}

impl Country {
	pub fn new(
		name: String,
		capital: Option<u32>,
		founder_species: Option<u32>,
		built_species: Option<u32>,
		starting_system: Option<u32>,
		last_update: i32,
		owned_worlds: HashSet<u32>,
		owned_systems: HashSet<u32>,
		species: Option<HashSet<u32>>
	) -> Self
	{
		Self {
			c_type: 0,
			capital: capital.unwrap_or(u32::MAX),
			founder_species: founder_species.unwrap_or(u32::MAX),
			built_species: built_species.unwrap_or(u32::MAX),
			starting_system: starting_system.unwrap_or(u32::MAX),
			name,
			last_update,
			owned_worlds,
			owned_systems,
			species: species.unwrap_or_default(),
		}
	}


	pub fn update_transient(&mut self, other: &Country) {
		self.last_update = other.last_update;
		self.owned_worlds.clone_from(&other.owned_worlds);
		self.owned_systems.clone_from(&other.owned_systems);
		self.species.clone_from(&other.species);
	}

	pub fn equals(&self, other: &Country) -> bool {
		self.c_type == other.c_type &&
		self.capital == other.capital &&
		self.founder_species == other.founder_species &&
		self.built_species == other.built_species &&
		self.starting_system == other.starting_system &&
		self.name == other.name
	}
}