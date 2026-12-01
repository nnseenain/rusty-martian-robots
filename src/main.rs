mod error;
mod parse;
mod robot;
mod world;

use std::env::args_os;
use std::fs::File;
use std::io::BufReader;
use std::process::ExitCode;

use error::Error;

fn main() -> ExitCode {
    match try_main() {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the input file named on the command line and returns the output.
/// Nothing is printed until the whole input has run, so invalid input
/// never produces partial output.
fn try_main() -> Result<String, Error> {
    let mut args = args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err(Error::Usage);
    };

    let file = File::open(&path).map_err(|source| Error::OpenFile {
        path: path.to_string_lossy().into_owned(),
        source,
    })?;

    let world = parse::run(BufReader::new(file))?;

    Ok(world
        .robots()
        .iter()
        .map(|robot| format!("{robot}\n"))
        .collect())
}
