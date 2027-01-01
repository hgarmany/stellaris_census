
use std::{
	fmt,
	str::FromStr
};

use serde::{
	Serialize,
	Deserialize,
	Deserializer
};

const STELLARIS_EPOCH_YEAR: i32 = 2200;
const DAYS_IN_YEAR: i32 = 360;
const DAYS_IN_MONTH: i32 = 30;

#[derive(Debug, Clone, Copy, Eq, PartialEq, PartialOrd)]
pub struct Date {
	pub year: i32,
	pub month: u8,
	pub day: u8,
}

#[derive(Debug)]
pub struct DateError {
	text: String
}

impl DateError {
	fn new(text: &str) -> Self {
		Self {
			text: text.to_owned()
		}
	}
}

impl fmt::Display for DateError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "invalid save date {}", self.text)
	}
}

impl std::error::Error for DateError {}

impl Default for Date {
	fn default() -> Self {
		Self {
			year: 2200,
			month: 1,
			day: 1
		}
	}
}

impl FromStr for Date {
	type Err = DateError;

	fn from_str(value: &str) -> Result<Self, Self::Err> {
		let parts: Vec<_> = value.split('.').collect();

		if parts.len() != 3 {
			return Err(DateError::new(value));
		}

		let year = parts[0].parse::<i32>().map_err(|_| DateError::new(value))?;
		let month = parts[1].parse::<u8>().map_err(|_| DateError::new(value))?;
		let day = parts[2].parse::<u8>().map_err(|_| DateError::new(value))?;

		if !(1..=12).contains(&month) || !(1..=30).contains(&day) {
			return Err(DateError::new(value));
		}

		Ok(Self { year, month, day })
	}
}

impl Serialize for Date {
	fn serialize<S: serde::Serializer>(&self, serializer: S)
		-> Result<S::Ok, S::Error>
	{
		serializer.serialize_str(&self.to_string())
	}
}

impl<'de> Deserialize<'de> for Date {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where D: Deserializer<'de>,
	{
		let value = String::deserialize(deserializer)?;
		value.parse().map_err(serde::de::Error::custom)
	}
}

impl Date {
	/**
	 * Prints the date in YYYY.MM.DD notation.
	 *
	 * @returns Formatted date string
	 */
	pub fn to_string(&self) -> String {
		format!("{}.{:0width$}.{:0width$}",
			self.year, self.month, self.day, width = 2)
	}

	/**
	 * Takes a primitive timestamp and converts it to a Date object.
	 * 
	 * @param [in] time A date in the Stellaris epoch
	 * @returns The same date as a Jomini object
	 */
	pub fn convert_epoch_time_to_date(time: i32) -> Option<Date> {
		if time == i32::MAX {
			return None;
		}

		let day: i32 = time.rem_euclid(DAYS_IN_MONTH) + 1;
		let month: i32 = time.rem_euclid(DAYS_IN_YEAR) / DAYS_IN_MONTH + 1;
		let year: i32 = time.div_euclid(DAYS_IN_YEAR) + STELLARIS_EPOCH_YEAR;

		Some(Date {
			year,
			month: u8::try_from(month).unwrap(),
			day: u8::try_from(day).unwrap()
		})
	}

	/**
	 * Takes a Date object and converts it to a primitive timestamp.
	 * 
	 * @param [in] time A Jomini Date object
	 * @returns The same date in the Stellaris epoch
	 */
	pub fn convert_date_to_epoch_time(date: &Date) -> i32 {
		(date.year as i32 - STELLARIS_EPOCH_YEAR) * DAYS_IN_YEAR +
			(date.month as i32 - 1) * DAYS_IN_MONTH +
			(date.day as i32 - 1)
	}
}