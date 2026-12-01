use std::env::args_os;
use std::error::Error;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Lines;

type FileLines = Lines<BufReader<File>>;
type Point = (u8, u8);

const GRID_BOUNDS: Point = (50, 50);

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::Display)]
enum Orientation {
    N,
    S,
    E,
    W,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString)]
enum Instruction {
    L,
    R,
    F,
}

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

struct World {
    max_pos: Point,
    lost_cells: Vec<Vec<bool>>,
    robots: Vec<Robot>,
}

impl World {
    fn new(max_pos: Point) -> Self {
        Self {
            max_pos,
            lost_cells: vec![vec![false; max_pos.0 as usize + 1]; max_pos.1 as usize + 1],
            robots: vec![],
        }
    }

    fn is_lost_at(&self, pos: Point) -> bool {
        self.lost_cells[pos.0 as usize][pos.1 as usize]
    }

    fn set_is_lost(&mut self, pos: Point) {
        self.lost_cells[pos.0 as usize][pos.1 as usize] = true;
    }

    fn add_robot(&mut self, location: InitialRobotLocation, instructions: &[Instruction]) {
        let InitialRobotLocation { x, y, orientation } = location;
        let mut robot = Robot::new(x, y, orientation);

        // The robot STARTED OFF out of bounds so it can't really
        // leave a "lost" scent so we don't update lost_cells in this case.
        // The other option of course would be to class this as an error.
        if x > self.max_pos.0 || y > self.max_pos.1 {
            robot.is_lost = true;
        } else {
            for instruction in instructions {
                robot.handle_instruction(instruction, &self);

                if robot.is_lost {
                    self.set_is_lost(robot.pos);
                    break;
                }
            }
        }

        self.robots.push(robot);
    }

    fn print_robot_locations(&self) {
        for robot in &self.robots {
            robot.print_output();
        }
    }
}

struct Robot {
    pos: Point,
    orientation: Orientation,
    is_lost: bool,
}

impl Robot {
    fn new(x: u8, y: u8, orientation: Orientation) -> Self {
        Self {
            pos: (x, y),
            orientation,
            is_lost: false,
        }
    }

    fn handle_instruction(&mut self, instruction: &Instruction, world: &World) {
        use Orientation::*;

        let (x, y) = self.pos;
        let (max_x, max_y) = world.max_pos;

        match instruction {
            // Left
            Instruction::L => match self.orientation {
                N => self.orientation = W,
                W => self.orientation = S,
                S => self.orientation = E,
                E => self.orientation = N,
            },

            // Right
            Instruction::R => match self.orientation {
                N => self.orientation = E,
                E => self.orientation = S,
                S => self.orientation = W,
                W => self.orientation = N,
            },

            // Forwards
            Instruction::F => match self.orientation {
                N if y < max_y => self.pos.1 += 1,
                N if !world.is_lost_at(self.pos) => self.is_lost = true,

                S if y > 0 => self.pos.1 -= 1,
                S if !world.is_lost_at(self.pos) => self.is_lost = true,

                E if x < max_x => self.pos.0 += 1,
                E if !world.is_lost_at(self.pos) => self.is_lost = true,

                W if x > 0 => self.pos.0 -= 1,
                W if !world.is_lost_at(self.pos) => self.is_lost = true,

                // If here, then we've detected a lost robot scent and so do nothing
                N | S | E | W => {}
            },
        }
    }

    fn print_output(&self) {
        let lost_text = if self.is_lost { "LOST" } else { "" };

        println!(
            "{} {} {} {}",
            self.pos.0, self.pos.1, self.orientation, lost_text
        );
    }
}

/// The spec says fields are "separated by whitespace", but the
/// parse_display format expects single spaces, so collapse any run of
/// spaces/tabs (and trim the ends) before parsing.
fn normalise_whitespace(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn get_file_lines() -> Result<FileLines, Box<dyn Error>> {
    let file_path = args_os().nth(1).ok_or("Missing input file.")?;
    let file = File::open(file_path)?;
    let lines = BufReader::new(file).lines();

    Ok(lines)
}

fn get_grid_max_pos(lines: &mut FileLines) -> Result<GridMaxPos, Box<dyn Error>> {
    let first_line = lines.next().ok_or("Could not read first line.")??;
    let max_pos = normalise_whitespace(&first_line).parse::<GridMaxPos>()?;

    if max_pos.x > GRID_BOUNDS.0 || max_pos.y > GRID_BOUNDS.1 {
        return Err("Grid size was out of bounds".into());
    }

    Ok(max_pos)
}

fn process_instructions(world: &mut World, lines: &mut FileLines) -> Result<(), Box<dyn Error>> {
    while let Some(line1) = lines.next() {
        let line1 = line1?;
        if line1.trim().is_empty() {
            break;
        }

        let location = normalise_whitespace(&line1).parse::<InitialRobotLocation>()?;

        let line2 = lines
            .next()
            .ok_or("Second line for instructions missing in this pair.")??;

        let line2 = line2.trim();

        if line2.len() >= 100 {
            return Err("Instruction string was 100 characters or more.".into());
        }

        let instructions = line2
            .trim()
            // split("") yields an empty &str at each end ("", "L", "R", "F", ""),
            // so drop those before parsing each character as an Instruction.
            .split("")
            .filter(|char| !char.is_empty())
            .map(|char| char.parse::<Instruction>())
            .collect::<Result<Vec<Instruction>, _>>()?;

        world.add_robot(location, &instructions);
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut lines = get_file_lines()?;
    let GridMaxPos { x, y } = get_grid_max_pos(&mut lines)?;

    let mut world = World::new((x, y));
    process_instructions(&mut world, &mut lines)?;
    world.print_robot_locations();

    Ok(())
}
