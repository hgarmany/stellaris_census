use std::{
	error::Error,
	fmt,
	io,
	path::PathBuf
};

#[derive(Debug)]
pub(crate) enum LocalizationError {
	InvalidRoot { path: PathBuf, source: io::Error },
	ReadFailure { path: PathBuf, source: io::Error }
}

impl fmt::Display for LocalizationError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			LocalizationError::InvalidRoot { path, source } =>
				write!(f, "{} is an invalid localization root: {}",
					path.display(), source.to_string()),
			LocalizationError::ReadFailure { path, source } =>
				write!(f, "failed to parse {}: {}",
					path.display(), source.to_string())
		}
	}
}

impl Error for LocalizationError {}

#[derive(Debug)]
pub struct SaveReadError {
	path: PathBuf,
	action: &'static str,
	source: Box<dyn Error>
}

impl fmt::Display for SaveReadError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "failed to {} save '{}': {}",
			self.action, self.path.display(), self.source.to_string())
	}
}

impl Error for SaveReadError {
	fn source(&self) -> Option<&(dyn Error + 'static)> {
		Some(self.source.as_ref())
	}
}

impl SaveReadError {
	pub fn new(path: &PathBuf, action: &'static str, err: impl Error + 'static)
		-> Self
	{
		Self {
			path: path.clone(),
			action,
			source: Box::new(err)
		}
	}
}

#[derive(Debug)]
pub struct SourceError {
	census_source: io::Error,
	save_source: SaveReadError
}

impl fmt::Display for SourceError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "could not import source: {}, {}",
			self.census_source, self.save_source)
	}
}

impl Error for SourceError {}

impl SourceError {
	pub fn new(census_source: io::Error, save_source: SaveReadError) -> Self {
		Self {
			census_source,
			save_source
		}
	}
}

#[derive(Debug)]
pub(crate) enum SettingsError {
	CurrentExe { source: io::Error },
	InvalidCountryId { value: String },
	InvalidOption { option: String },
	MissingValue { option: String },
	NoParent { path: PathBuf }
}

impl fmt::Display for SettingsError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			SettingsError::CurrentExe { source } =>
				write!(f, "{}", source.to_string()),
			SettingsError::InvalidCountryId { value } =>
				write!(f, "{value:?} is not a valid country id"),
			SettingsError::InvalidOption { option } =>
				write!(f, "{option} is not a valid option"),
			SettingsError::MissingValue { option } =>
				write!(f, "{option} requires a value"),
			SettingsError::NoParent { path } =>
				write!(f, "{} has no parent directory", path.display())
		}
	}
}

impl Error for SettingsError {}