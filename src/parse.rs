use std::error::Error;
use std::io::{self, BufRead};

use crate::robot::{Instruction, Orientation, Robot};
use crate::world::{Point, World};

const GRID_BOUNDS: Point = Point { x: 50, y: 50 };

#[derive(Debug, parse_display::FromStr)]
#[display("{x} {y}")]
struct GridMaxPos {
    x: u8,
    y: u8,
}

#[derive(Debug, parse_display::FromStr)]
#[display("{x} {y} {orientation}")]
struct InitialRobotLocation {
    x: u8,
    y: u8,
    orientation: Orientation,
}

/// Reads the whole input and runs each robot in turn, returning the
/// world with every robot's final state.
pub fn run(input: impl BufRead) -> Result<World, Box<dyn Error>> {
    let mut lines = input.lines();
    let GridMaxPos { x, y } = get_grid_max_pos(&mut lines)?;

    let mut world = World::new(Point { x, y });
    process_instructions(&mut world, &mut lines)?;

    Ok(world)
}

/// The spec says fields are "separated by whitespace", but the
/// parse_display format expects single spaces, so collapse any run of
/// spaces/tabs (and trim the ends) before parsing.
fn normalise_whitespace(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn get_grid_max_pos(
    lines: &mut impl Iterator<Item = io::Result<String>>,
) -> Result<GridMaxPos, Box<dyn Error>> {
    let first_line = lines.next().ok_or("Could not read first line.")??;
    let max_pos = normalise_whitespace(&first_line).parse::<GridMaxPos>()?;

    if max_pos.x > GRID_BOUNDS.x || max_pos.y > GRID_BOUNDS.y {
        return Err("Grid size was out of bounds".into());
    }

    Ok(max_pos)
}

fn process_instructions(
    world: &mut World,
    lines: &mut impl Iterator<Item = io::Result<String>>,
) -> Result<(), Box<dyn Error>> {
    while let Some(line1) = lines.next() {
        let line1 = line1?;
        if line1.trim().is_empty() {
            break;
        }

        let InitialRobotLocation { x, y, orientation } =
            normalise_whitespace(&line1).parse::<InitialRobotLocation>()?;

        let line2 = lines
            .next()
            .ok_or("Second line for instructions missing in this pair.")??;

        let line2 = line2.trim();

        if line2.len() >= 100 {
            return Err("Instruction string was 100 characters or more.".into());
        }

        let instructions = line2
            // split("") yields an empty &str at each end ("", "L", "R", "F", ""),
            // so drop those before parsing each character as an Instruction.
            .split("")
            .filter(|char| !char.is_empty())
            .map(|char| char.parse::<Instruction>())
            .collect::<Result<Vec<Instruction>, _>>()?;

        world.add_robot(Robot::new(x, y, orientation), &instructions);
    }

    Ok(())
}
