mod args;
mod census;
mod country;
mod date;
mod error;
mod jomini_import;
mod localization;
mod species;
mod star;
mod world;

use std::{
	env,
	error::Error,
	process::ExitCode
};

use args::Settings;
use census::Census;
use jomini_import::RawSave;
use localization::LocalizationMap;

fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
	if args.len() < 1 {
		println!("usage: stellaris_census save_file_1 \
			[save_file_2 ...] [-c country_id_1 ...] \
			[-l localization_dir_1 ...] [-o output_file]");
		return Ok(());
	}

	// parse command line arguments
	let settings = Settings::parse_args(args)?;

	// apply settings changes
	settings.press()?;

	// generate localization scheme
	let localizations = LocalizationMap::load(&settings.localizations)?;

	// read sources into census
	for source in settings.sources.iter() {
		// IF Census can import directly, then do so

		// ELSE Try Stellaris save import
		let import = RawSave::import(source)?;
		//println!("{import:?}");
		let census = Census::from_raw_save(&import, &localizations, &settings.target_countries);
		
		if let Some(output) = &settings.output {
			census.export(output)?;
		} else {
			census.print();
		}
	}

	// write to command line or output file


	Ok(())
}

fn main() -> ExitCode {
	match run(env::args().skip(1).collect()) {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("Error: {error}");
			ExitCode::FAILURE
		}
	}
}