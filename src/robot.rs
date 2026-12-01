use crate::world::{Point, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::Display)]
pub enum Orientation {
    N,
    S,
    E,
    W,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString)]
pub enum Instruction {
    L,
    R,
    F,
}

pub struct Robot {
    pub pos: Point,
    pub orientation: Orientation,
    pub is_lost: bool,
}

impl Robot {
    pub fn new(x: u8, y: u8, orientation: Orientation) -> Self {
        Self {
            pos: (x, y),
            orientation,
            is_lost: false,
        }
    }

    pub fn handle_instruction(&mut self, instruction: &Instruction, world: &World) {
        use Orientation::*;

        let (x, y) = self.pos;
        let (max_x, max_y) = world.max_pos();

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

    pub fn print_output(&self) {
        let lost_text = if self.is_lost { "LOST" } else { "" };

        println!(
            "{} {} {} {}",
            self.pos.0, self.pos.1, self.orientation, lost_text
        );
    }
}
