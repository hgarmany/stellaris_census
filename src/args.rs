use std::{
	collections::HashSet,
	env,
	error::Error,
	fs,
	fs::File,
	path::PathBuf
};

use serde::{
	Serialize,
	Deserialize
};

use crate::error::SettingsError;

const META: &str = "meta";

#[derive(Eq, PartialEq)]
enum ArgType {
	CountryId,
	LocalizationPath,
	OutputPath,
	SourcePath
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
	pub localizations: HashSet<PathBuf>,
	#[serde(skip)]
	pub sources: HashSet<PathBuf>,
	pub target_countries: HashSet<u32>,
	#[serde(skip)]
	pub output: Option<PathBuf>
}

fn is_option_format(arg: &str) -> bool {
	arg.len() == 2 && arg.starts_with('-') ||
	arg.len() > 2 && arg.starts_with("--")
}

fn path_from_exe(path: &str) -> Result<PathBuf, SettingsError> {
	let exe = env::current_exe()
		.map_err(|source| SettingsError::CurrentExe { source })?;
	let exe_dir = exe.parent()
		.ok_or( SettingsError::NoParent { path: exe.clone() })?;
	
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

		let settings_path: PathBuf = path_from_exe(META)?;
		let mut settings = fs::read_to_string(&settings_path).ok()
			.and_then(|buffer| serde_json::from_str::<Settings>(&buffer).ok())
			.unwrap_or_default();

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
						if is_option_format(arg) {
							return Err(SettingsError::InvalidOption {
								option: String::from(arg)
							});
						}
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