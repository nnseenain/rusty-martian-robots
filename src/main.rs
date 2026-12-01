mod error;
mod parse;
mod robot;
mod world;

use std::env::args_os;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::process::ExitCode;

use error::Error;

fn main() -> ExitCode {
    match try_main() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the input file named on the command line and prints the output.
/// Nothing is printed until the whole input has run, so invalid input
/// never produces partial output.
fn try_main() -> Result<(), Error> {
    let mut args = args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err(Error::Usage);
    };

    let file = File::open(&path).map_err(|source| Error::OpenFile {
        path: path.to_string_lossy().into_owned(),
        source,
    })?;

    let world = parse::run(BufReader::new(file))?;

    let output: String = world
        .robots()
        .iter()
        .map(|robot| format!("{robot}\n"))
        .collect();

    // print! would panic if stdout fails (closed pipe, full disk).
    io::stdout()
        .write_all(output.as_bytes())
        .map_err(Error::Write)
}
