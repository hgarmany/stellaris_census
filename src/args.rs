use std::{
	collections::HashSet,
	env,
	error::Error,
	fmt,
	fs::File,
	io,
	path::{
		Path,
		PathBuf
	}
};

use serde::{
	Serialize,
	Deserialize
};

use crate::args::SettingsError::CurrentExe;

const META: &str = "meta";

#[derive(Eq, PartialEq)]
enum ArgType {
	CountryId,
	LocalizationPath,
	OutputPath,
	SourcePath
}

#[derive(Default, Serialize, Deserialize)]
pub struct Settings {
	localizations: HashSet<PathBuf>,
	#[serde(skip)]
	sources: HashSet<PathBuf>,
	target_countries: HashSet<u32>,
	#[serde(skip)]
	output: Option<PathBuf>
}

#[derive(Debug)]
pub(crate) enum SettingsError {
	CurrentExe { source: io::Error },
	InvalidCountryId { value: String },
	InvalidOption { option: String },
	MissingValue { option: String },
	NoParent { path: String }
}

impl fmt::Display for SettingsError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			SettingsError::CurrentExe { source } =>
				write!(f, "{source:?}"),
			SettingsError::InvalidCountryId { value } =>
				write!(f, "{value:?} is not a valid country id"),
			SettingsError::InvalidOption { option } =>
				write!(f, "{option} is not a valid option"),
			SettingsError::MissingValue { option } =>
				write!(f, "{option} requires a value"),
			SettingsError::NoParent { path } =>
				write!(f, "{path} has no parent directory")
		}
	}
}

impl Error for SettingsError {}

fn is_option_format(arg: &str) -> bool {
	arg.len() == 2 && arg.starts_with('-') ||
	arg.len() > 2 && arg.starts_with("--")
}

fn path_from_exe(path: &str) -> Result<PathBuf, SettingsError> {
	let exe = env::current_exe()
		.map_err(|source| SettingsError::CurrentExe { source })?;
	let exe_dir = exe.parent()
		.ok_or_else(|| SettingsError::NoParent {
			path: exe.display().to_string()
		})?;
	
	Ok(exe_dir.join(path))
}

impl Settings {
	fn push_to_settings(&mut self, arg_type: &mut ArgType, arg: &str)
		-> Result<(), SettingsError>
	{
		match arg_type {
			ArgType::CountryId => {
				let Ok(country_id) = arg.trim().parse::<u32>() else {
					return Err(SettingsError::InvalidCountryId {
						value: arg.to_owned()
					});
				};
				self.target_countries.insert(country_id);
			},
			ArgType::LocalizationPath => {
				self.localizations.insert(PathBuf::from(arg));
			},
			ArgType::OutputPath => {
				self.output = Some(PathBuf::from(arg));
				*arg_type = ArgType::SourcePath;
			},
			ArgType::SourcePath => {
				self.sources.insert(PathBuf::from(arg));
			}
		};

		Ok(())
	}

	pub fn parse_args(args: Vec<String>) -> Result<Self, SettingsError> {
		let mut arg_type = ArgType::SourcePath;
		let mut pending_option: Option<String> = None;
		let mut settings = Settings::default();

		let settings_path = path_from_exe(META)?;

		// separate arguments into groups
		for arg in args.iter() {
			if pending_option.is_some() {
				if is_option_format(arg) {
					return Err(SettingsError::MissingValue {
						option: pending_option.unwrap()
					});
				} else {
					settings.push_to_settings(&mut arg_type, arg)?;
					pending_option = None;
				}
			} else {
				match arg.as_str() {
					"-c" | "--country" => {
						arg_type = ArgType::CountryId;
						settings.target_countries.clear();
						pending_option = Some(arg.clone());
					},
					"-l" | "--local" | "--localization" => {
						arg_type = ArgType::LocalizationPath;
						pending_option = Some(arg.clone());
					},
					"-o" | "--out" | "--output" => {
						arg_type = ArgType::OutputPath;
						pending_option = Some(arg.clone());
					},
					"--clear" => {
						if arg_type == ArgType::LocalizationPath {
							settings.localizations.clear();
						}
						pending_option = None;
					},
					arg => {
						settings.push_to_settings(&mut arg_type, arg)?;
						pending_option = None;
					}
				}
			}
		}

		Ok(settings)
	}

	pub fn press(&self) -> Result<(), Box<dyn Error>> {
		let settings_file = File::create(path_from_exe(META)?)?;
		serde_json::to_writer_pretty(settings_file, self)?;

		Ok(())
	}
}