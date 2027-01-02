use std::{
	collections::{
		HashMap,
		hash_map::Entry
	},
	mem
};

use serde::{
	Serialize,
	Deserialize
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Versioned<T> {
	data: T,
	date: i32
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VersionHistory<T> {
	versions: Vec<Versioned<T>> // chronologically ordered list of versions
}

pub trait VersionedData {
	fn equals(&self, other: &Self) -> bool;
	fn update_transient(&mut self, other: &Self) {}
}

impl<T: VersionedData> VersionHistory<T> {
	pub fn new(data: T, date: i32) -> Self {
		Self {
			versions: vec![Versioned { data, date }]
		}
	}

	pub fn current(&self) -> &T {
		&self.versions.last().unwrap().data
	}

	pub fn historical(&self, date: i32) -> Option<&T> {
		let mut result: Option<&T> = None;

		for version in self.iter().rev() {
			if version.date > date {
				break;
			}
			
			result = Some(&version.data);
		}

		result
	}

	/**
	 * Merge two version histories into one.
	 * Versions join in chronological order, excluding duplicates.
	 *
	 * @param [in] other Version history to be joined to this one
	 */
	pub fn join(&mut self, other: Self) {
		let mut versions = mem::take(&mut self.versions);
		versions.extend(other.versions);

		versions.sort_by_key(|version| version.date);

		let mut joined: Vec<Versioned<T>> = Vec::new();

		// do not add in immediate duplicates of other versions
		for version in versions {
			if !joined.last().is_some_and(
				|prev| prev.data.equals(&version.data)) {
				joined.push(version);
			}
		}

		self.versions = joined;
	}

	pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Versioned<T>> {
		self.versions.iter()
	}

	pub fn push(&mut self, data: T, date: i32) -> bool {
		if let Some(current) = self.versions.last_mut() &&
			current.data.equals(&data)
		{
			current.data.update_transient(&data);
			return false;
		}

		self.versions.push(Versioned { data, date });
		true
	}
}

pub type VMap<T> = HashMap<u32, VersionHistory<T>>;