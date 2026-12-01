use crate::robot::{Instruction, Robot};

pub type Point = (u8, u8);

pub struct World {
    max_pos: Point,
    lost_cells: Vec<Vec<bool>>,
    robots: Vec<Robot>,
}

impl World {
    pub fn new(max_pos: Point) -> Self {
        Self {
            max_pos,
            lost_cells: vec![vec![false; max_pos.0 as usize + 1]; max_pos.1 as usize + 1],
            robots: vec![],
        }
    }

    pub fn max_pos(&self) -> Point {
        self.max_pos
    }

    pub fn is_lost_at(&self, pos: Point) -> bool {
        self.lost_cells[pos.0 as usize][pos.1 as usize]
    }

    fn set_is_lost(&mut self, pos: Point) {
        self.lost_cells[pos.0 as usize][pos.1 as usize] = true;
    }

    pub fn add_robot(&mut self, mut robot: Robot, instructions: &[Instruction]) {
        let (x, y) = robot.pos;

        // The robot STARTED OFF out of bounds so it can't really
        // leave a "lost" scent so we don't update lost_cells in this case.
        // The other option of course would be to class this as an error.
        if x > self.max_pos.0 || y > self.max_pos.1 {
            robot.is_lost = true;
        } else {
            for instruction in instructions {
                robot.handle_instruction(instruction, self);

                if robot.is_lost {
                    self.set_is_lost(robot.pos);
                    break;
                }
            }
        }

        self.robots.push(robot);
    }

    pub fn print_robot_locations(&self) {
        for robot in &self.robots {
            robot.print_output();
        }
    }
}
