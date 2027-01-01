use std::{
	collections::{
		HashMap,
		HashSet
	},
	fs,
	path::PathBuf
};

use crate::{
	error::LocalizationError,
	jomini_import::RawSaveName
};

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

/**
 * Separate localization into key-value pair.
 *
 * @param [in] line Single entry of localization data
 * @returns A localization key and its translation, or nothing if invalid
 */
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

/**
 * Search the source path in depth for valid localization data and add to map.
 *
 * @param [in] source Source directory to be searched
 * @param [out] map Accumulated localization data
 * @param [in] root_priority Preference value for all translations gathered
 * @returns Localized name string
 */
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
			// recursively search subdirectories
			load_localization_tree(&path, map, root_priority)?;
			continue;
		}

		// evaluate path for valid targeting
		let is_english = path.components()
			.any(|substr| substr.as_os_str() == ENGLISH);
		let is_yaml = path.extension().is_some_and(|ext| ext == "yml");

		if is_english && is_yaml {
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
	/**
	 * Import localization data from YAML file sets.
	 *
	 * @param [in] Directory paths containing localization data 
	 * @returns Translation map of localization keys to localizations
	 */
	pub fn load(sources: &HashSet<PathBuf>)
		-> Result<LocalizationMap, LocalizationError>
	{
		let mut map = LocalizationMap::default();

		for (priority, source) in sources.iter().enumerate() {
			load_localization_tree(source, &mut map, priority)?;
		}

		Ok(map)
	}

	/**
	 * Pick the most preferred translation for a localization key.
	 *
	 * @param [in] key query
	 * @returns Localized string, or nothing if key doesn't match
	 */
	pub fn lookup(&self, key: &str) -> Option<String> {
		let entries = self.map.get(key)?;

		if let Some(best) = entries.iter().max_by_key(|&entry| entry.root_priority) {
			return Some(best.value.clone());
		}

		None
	}

	/**
	 * Derive a plain, localized name from localization components.
	 *
	 * @param [in] template String of template hooks and tools to be translated
	 * @returns Localized name string
	 */
	fn resolve_template(
		&self,
		template: &String,
		subelements: &HashMap<String, String>
	) -> String
	{
		let mut result = String::new();
		let chars: Vec<char> = template.chars().collect();
		let mut index = 0;

		while index < chars.len() {
			let c = chars[index];

			if c == '$' || c == '%' {
				if let Some(relative_end) = chars[index + 1..].iter()
					.position(|character| *character == c)
				{
					let end = index + 1 + relative_end;

					let token: String = chars[index + 1..end]
						.iter()
						.collect();

					let replacement = match token.to_uppercase().as_str() {
						"ADJ" | "ADJECTIVE" => {
							let mut parts = Vec::new();

							if let Some(value) = subelements.get("adjective") {
								if !value.is_empty() {
									parts.push(value.as_str());
								}
							}

							if let Some(value) = subelements.get("1") {
								if !value.is_empty() {
									parts.push(value.as_str());
								}
							}

							Some(parts.join(" "))
						},
						_ => subelements.get(&token).cloned()
							.or(self.lookup(&token))
					};

					match replacement {
						Some(value) => result.push_str(&value),
						None => result.extend(&chars[index..=end])
					}

					index = end + 1;
					continue;
				}
			}

			result.push(c);
			index += 1;
		}

		result
	}

	/**
	 * Recursively compile localized name.
	 *
	 * @param [in] name Nested data structure describing name formula
	 * @param [in] depth Number of recursions since the name root
	 * @returns Localized name segment string
	 */
	fn resolve_name_recursive(
		&self,
		name: &RawSaveName,
		depth: usize
	) -> String
	{
		const MAX_DEPTH: usize = 32;
		if depth > MAX_DEPTH || name.literal == Some(true) {
			return name.key.clone();
		}

		let subelements: HashMap<String, String> = name.variables.as_deref()
			.unwrap_or_default().into_iter()
			.map(|variable| {
				(
					variable.key.clone(),
					self.resolve_name_recursive(&variable.value, depth + 1)
				)
			}).collect();

		let template = self.lookup(&name.key)
			.unwrap_or(name.key.clone());

		self.resolve_template(&template, &subelements)
	}

	/**
	 * Derive a plain, localized name from a save data template.
	 *
	 * @param [in] name Nested data structure describing name formula
	 * @returns Localized name string
	 */
	pub fn resolve_name(
		&self,
		name: Option<&RawSaveName>,
		default: &str
	) -> String
	{
		name.map(|name| self.resolve_name_recursive(name, 0))
			.unwrap_or(String::from(default))
	}
}