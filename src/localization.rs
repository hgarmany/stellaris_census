use std::{
	collections::{
		HashMap,
		HashSet
	},
	fs,
	path::PathBuf
};

use crate::error::LocalizationError;

const ENGLISH: &'static str = "english";

#[derive(Debug)]
struct LocalizationEntry {
	source: usize,
	root_priority: usize,
	value: String
}

#[derive(Debug, Default)]
pub struct LocalizationMap {
	sources: Vec<PathBuf>,
	map: HashMap<String, Vec<LocalizationEntry>>
}

fn parse_localization_line(line: &str) -> Option<(String, String)> {
	let line = line.trim();

	if line.is_empty() || line.starts_with('#') {
		return None;
	}

	let (key, value) = line.split_once(':')?;
	let key = key.trim().to_string();

	if key.is_empty() {
		return None;
	}

	let value_start = value.find('"')? + 1;
	let value_end = value.rfind('"')?;
	let value = (value_start <= value_end)
		.then(|| value[value_start..value_end].to_string())?;

	Some((key, value))
}

fn load_localization_tree(
	source: &PathBuf,
	map: &mut LocalizationMap,
	root_priority: usize
) -> Result<(), LocalizationError>
{
	let entries = fs::read_dir(source)
		.map_err(|err| LocalizationError::InvalidRoot {
			path: source.clone(), source: err
		})?;

	for entry in entries {
		let path = entry.map_err(|err| LocalizationError::InvalidRoot {
			path: source.clone(), source: err
		})?.path();

		if path.is_dir() {
			// recursively search all directories
			load_localization_tree(&path, map, root_priority)?;
			continue;
		}

		// evaluate path for valid targeting
		let is_english = path.components()
			.any(|substr| substr.as_os_str() == ENGLISH);
		let is_name_list = path.components()
			.any(|substr| substr.as_os_str() == "name_lists" ||
				substr.as_os_str() == "random_names");
		let is_yaml = path.extension().is_some_and(|ext| ext == "yml");

		if is_english && is_name_list && is_yaml {
			// import localization data
			let contents = fs::read_to_string(&path)
				.map_err(|err| LocalizationError::ReadFailure {
					path: path.clone(), source: err
				})?;

			let path_idx = map.sources.len();
			map.sources.push(path.clone());

			for line in contents.lines() {
				if let Some((key, value)) = parse_localization_line(line) {
					map.map.entry(key).or_default().push(LocalizationEntry {
						source: path_idx,
						value,
						root_priority
					});
				}
			}
		}
	}

	Ok(())
}

impl LocalizationMap {
	pub fn load(sources: &HashSet<PathBuf>)
		-> Result<LocalizationMap, LocalizationError>
	{
		let mut map = LocalizationMap::default();

		for (priority, source) in sources.iter().enumerate() {
			load_localization_tree(source, &mut map, priority);
		}

		Ok(map)
	}

	pub fn lookup(&self, key: &str) -> Option<String> {
		let entries = self.map.get(key)?;

		if let Some(best) = entries.iter().max_by_key(|&entry| entry.root_priority) {
			return Some(best.value.clone());
		}

		None
	}
}