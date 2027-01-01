use serde::{
	Serialize,
	Deserialize
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Versioned<T> {
	data: T,
	date: i32
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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