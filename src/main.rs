mod parse;
mod robot;
mod world;

use std::env::args_os;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;

fn main() -> Result<(), Box<dyn Error>> {
    let file_path = args_os().nth(1).ok_or("Missing input file.")?;
    let file = File::open(file_path)?;

    let world = parse::run(BufReader::new(file))?;
    for robot in world.robots() {
        println!("{robot}");
    }

    Ok(())
}
