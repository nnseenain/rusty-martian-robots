use std::fmt;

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
            pos: Point { x, y },
            orientation,
            is_lost: false,
        }
    }

    pub fn handle_instruction(&mut self, instruction: &Instruction, world: &World) {
        use Orientation::*;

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
            Instruction::F => {
                let target = cell_ahead(self.pos, self.orientation, world.max_pos());
                self.step_to(target, world);
            }
        }
    }

    /// Moves to `target`, or handles stepping off the grid when it is None:
    /// a scent at the current point means the move is ignored, otherwise
    /// the robot is lost (and `World` leaves a scent where it stands).
    fn step_to(&mut self, target: Option<Point>, world: &World) {
        match target {
            Some(next) => self.pos = next,
            None if world.has_scent(self.pos) => {}
            None => self.is_lost = true,
        }
    }
}

/// The output line for a robot: "x y orientation", plus " LOST" if it
/// fell off the grid.
impl fmt::Display for Robot {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let lost_text = if self.is_lost { " LOST" } else { "" };

        write!(
            f,
            "{} {} {}{}",
            self.pos.x, self.pos.y, self.orientation, lost_text
        )
    }
}

/// The grid point one step ahead in `orientation`, or None if that step
/// would leave the grid (below 0 or beyond `max`).
fn cell_ahead(pos: Point, orientation: Orientation, max: Point) -> Option<Point> {
    use Orientation::*;

    let Point { x, y } = pos;

    // + 1 can't overflow: the grid is at most 50 x 50, and a robot that
    // starts off the grid never runs instructions (see World::add_robot).
    let (x, y) = match orientation {
        N => (x, y + 1),
        S => (x, y.checked_sub(1)?),
        E => (x + 1, y),
        W => (x.checked_sub(1)?, y),
    };
    let next = Point { x, y };

    (next.x <= max.x && next.y <= max.y).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Orientation::*;

    const MAX: Point = Point { x: 5, y: 3 };

    fn p(x: u8, y: u8) -> Point {
        Point { x, y }
    }

    fn turned(orientation: Orientation, instructions: &[Instruction]) -> Orientation {
        let world = World::new(MAX);
        let mut robot = Robot::new(2, 2, orientation);
        for instruction in instructions {
            robot.handle_instruction(instruction, &world);
        }
        assert_eq!(robot.pos, p(2, 2), "turning must not move the robot");
        robot.orientation
    }

    #[test]
    fn left_turns_anticlockwise() {
        use Instruction::L;
        assert_eq!(turned(N, &[L]), W);
        assert_eq!(turned(W, &[L]), S);
        assert_eq!(turned(S, &[L]), E);
        assert_eq!(turned(E, &[L]), N);
    }

    #[test]
    fn right_turns_clockwise() {
        use Instruction::R;
        assert_eq!(turned(N, &[R]), E);
        assert_eq!(turned(E, &[R]), S);
        assert_eq!(turned(S, &[R]), W);
        assert_eq!(turned(W, &[R]), N);
    }

    #[test]
    fn displays_position_and_orientation_with_no_trailing_space() {
        let robot = Robot::new(1, 1, E);
        assert_eq!(robot.to_string(), "1 1 E");
    }

    #[test]
    fn displays_lost_after_orientation() {
        let mut robot = Robot::new(3, 3, N);
        robot.is_lost = true;
        assert_eq!(robot.to_string(), "3 3 N LOST");
    }

    #[test]
    fn cell_ahead_moves_one_step_in_each_direction() {
        assert_eq!(cell_ahead(p(2, 2), N, MAX), Some(p(2, 3)));
        assert_eq!(cell_ahead(p(2, 2), S, MAX), Some(p(2, 1)));
        assert_eq!(cell_ahead(p(2, 2), E, MAX), Some(p(3, 2)));
        assert_eq!(cell_ahead(p(2, 2), W, MAX), Some(p(1, 2)));
    }

    #[test]
    fn cell_ahead_is_none_off_each_edge() {
        assert_eq!(cell_ahead(p(2, 3), N, MAX), None);
        assert_eq!(cell_ahead(p(2, 0), S, MAX), None);
        assert_eq!(cell_ahead(p(5, 2), E, MAX), None);
        assert_eq!(cell_ahead(p(0, 2), W, MAX), None);
    }
}
