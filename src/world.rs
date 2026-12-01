use std::collections::HashSet;

use crate::robot::{Instruction, Robot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: u8,
    pub y: u8,
}

pub struct World {
    max_pos: Point,
    /// Grid points a robot was lost from. A later robot at one of these
    /// points ignores any instruction that would take it off the grid.
    scents: HashSet<Point>,
    robots: Vec<Robot>,
}

impl World {
    pub fn new(max_pos: Point) -> Self {
        Self {
            max_pos,
            scents: HashSet::new(),
            robots: vec![],
        }
    }

    pub fn max_pos(&self) -> Point {
        self.max_pos
    }

    pub fn has_scent(&self, pos: Point) -> bool {
        self.scents.contains(&pos)
    }

    pub fn robots(&self) -> &[Robot] {
        &self.robots
    }

    pub fn add_robot(&mut self, mut robot: Robot, instructions: &[Instruction]) {
        let Point { x, y } = robot.pos;

        // The robot STARTED OFF out of bounds so it can't really
        // leave a "lost" scent so we don't add a scent in this case.
        // The other option of course would be to class this as an error.
        if x > self.max_pos.x || y > self.max_pos.y {
            robot.is_lost = true;
        } else {
            for instruction in instructions {
                robot.handle_instruction(instruction, self);

                if robot.is_lost {
                    self.scents.insert(robot.pos);
                    break;
                }
            }
        }

        self.robots.push(robot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robot::Instruction::*;
    use crate::robot::Orientation::*;

    // Regression: scents used to live in a Vec<Vec<bool>> allocated [y][x]
    // but indexed [x][y]. On a grid that wasn't square, a scent lookup at
    // an x beyond max_y (or a y beyond max_x) went out of bounds and panicked.

    #[test]
    fn lost_off_east_edge_of_wide_grid() {
        let mut world = World::new(Point { x: 5, y: 3 });
        world.add_robot(Robot::new(5, 1, E), &[F]);

        let robot = &world.robots()[0];
        assert!(robot.is_lost);
        assert_eq!(robot.pos, Point { x: 5, y: 1 });
        assert!(world.has_scent(Point { x: 5, y: 1 }));
    }

    #[test]
    fn lost_off_north_edge_of_tall_grid() {
        let mut world = World::new(Point { x: 3, y: 5 });
        world.add_robot(Robot::new(1, 5, N), &[F]);

        let robot = &world.robots()[0];
        assert!(robot.is_lost);
        assert_eq!(robot.pos, Point { x: 1, y: 5 });
        assert!(world.has_scent(Point { x: 1, y: 5 }));
    }

    #[test]
    fn scent_makes_a_later_robot_ignore_the_move_off_the_grid() {
        let mut world = World::new(Point { x: 5, y: 3 });
        world.add_robot(Robot::new(0, 3, N), &[F]);

        // Off the west edge (ignored), turn N, off the north edge (ignored),
        // then turn round and move S, which is still allowed.
        world.add_robot(Robot::new(0, 3, W), &[F, R, F, L, L, F]);

        let robot = &world.robots()[1];
        assert!(!robot.is_lost);
        assert_eq!(robot.pos, Point { x: 0, y: 2 });
        assert_eq!(robot.orientation, S);
    }

    #[test]
    fn scent_only_protects_the_point_it_was_left_at() {
        let mut world = World::new(Point { x: 5, y: 3 });
        world.add_robot(Robot::new(0, 3, N), &[F]);
        world.add_robot(Robot::new(1, 3, N), &[F]);

        let robot = &world.robots()[1];
        assert!(robot.is_lost);
        assert!(world.has_scent(Point { x: 1, y: 3 }));
    }

    #[test]
    fn lost_robot_ignores_its_remaining_instructions() {
        let mut world = World::new(Point { x: 5, y: 3 });
        world.add_robot(Robot::new(5, 3, E), &[F, L, F]);

        let robot = &world.robots()[0];
        assert!(robot.is_lost);
        assert_eq!(robot.pos, Point { x: 5, y: 3 });
        assert_eq!(robot.orientation, E);
    }

    #[test]
    fn robot_starting_off_the_grid_is_lost_without_leaving_a_scent() {
        let mut world = World::new(Point { x: 5, y: 3 });
        // Facing W, F would bring it onto the grid at (5, 1) if it ran.
        world.add_robot(Robot::new(6, 1, W), &[F]);

        let robot = &world.robots()[0];
        assert!(robot.is_lost);
        assert_eq!(robot.pos, Point { x: 6, y: 1 });
        assert!(world.scents.is_empty());
    }
}
