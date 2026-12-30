mod args;
mod census;
mod country;
mod date;
mod species;
mod star;
mod world;

use std::{
	env,
	error::Error,
	process::ExitCode
};

use args::Settings;

fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
	// parse command line arguments
	let settings = Settings::parse_args(args)?;

	// apply settings changes
	settings.press()?;

	// generate localization scheme


	// read sources into census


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