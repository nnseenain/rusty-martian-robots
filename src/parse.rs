use std::io::BufRead;

use crate::error::Error;
use crate::robot::{Instruction, Orientation, Robot};
use crate::world::{Point, World};

/// The spec: "The maximum value for any coordinate is 50."
const MAX_COORDINATE: u8 = 50;

/// The spec: "All instruction strings will be less than 100 characters".
const MAX_INSTRUCTION_LENGTH: usize = 100;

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
pub fn run(input: impl BufRead) -> Result<World, Error> {
    // Pair each line with its line number (from 1) for error messages.
    let mut lines = input.lines().enumerate().map(|(i, line)| {
        let line_no = i + 1;
        line.map(|text| (line_no, text))
            .map_err(|source| Error::Read {
                line: line_no,
                source,
            })
    });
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
    lines: &mut impl Iterator<Item = Result<(usize, String), Error>>,
) -> Result<GridMaxPos, Error> {
    let (line_no, first_line) = lines.next().ok_or(Error::MissingGrid)??;

    let max_pos = normalise_whitespace(&first_line)
        .parse::<GridMaxPos>()
        .map_err(|_| Error::Malformed {
            line: line_no,
            expected: r#"the grid size, like "5 3""#,
            found: first_line.clone(),
        })?;

    if max_pos.x > MAX_COORDINATE || max_pos.y > MAX_COORDINATE {
        return Err(Error::GridTooLarge {
            x: max_pos.x,
            y: max_pos.y,
            max: MAX_COORDINATE,
        });
    }

    Ok(max_pos)
}

fn process_instructions(
    world: &mut World,
    lines: &mut impl Iterator<Item = Result<(usize, String), Error>>,
) -> Result<(), Error> {
    while let Some(line1) = lines.next() {
        let (line1_no, line1) = line1?;

        // The spec doesn't mention blank lines, so skip any between robots
        // (or at the end of the file) rather than dropping later robots.
        // The line straight after a position is always its instructions,
        // though, so an empty one there means no moves.
        if line1.trim().is_empty() {
            continue;
        }

        let InitialRobotLocation { x, y, orientation } = normalise_whitespace(&line1)
            .parse::<InitialRobotLocation>()
            .map_err(|_| Error::Malformed {
                line: line1_no,
                expected: r#"a robot position, like "1 1 E""#,
                found: line1.clone(),
            })?;

        // Above 50 breaks the spec outright, so it's bad input. A start
        // within 50 but outside this grid is the spec's grey area: World
        // reports that robot as LOST (see World::add_robot).
        if x > MAX_COORDINATE || y > MAX_COORDINATE {
            return Err(Error::PositionTooLarge {
                line: line1_no,
                x,
                y,
                max: MAX_COORDINATE,
            });
        }

        let (line2_no, line2) = lines.next().ok_or(Error::MissingInstructions {
            line: line1_no + 1,
            position_line: line1_no,
        })??;

        let line2 = line2.trim();
        let length = line2.chars().count();

        if length >= MAX_INSTRUCTION_LENGTH {
            return Err(Error::InstructionsTooLong {
                line: line2_no,
                length,
                max: MAX_INSTRUCTION_LENGTH,
            });
        }

        let instructions = line2
            // split("") yields an empty &str at each end ("", "L", "R", "F", ""),
            // so drop those before parsing each character as an Instruction.
            .split("")
            .filter(|char| !char.is_empty())
            .map(|char| {
                char.parse::<Instruction>()
                    .map_err(|_| Error::UnknownInstruction {
                        line: line2_no,
                        instruction: char.to_string(),
                    })
            })
            .collect::<Result<Vec<Instruction>, _>>()?;

        world.add_robot(Robot::new(x, y, orientation), &instructions);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `input` and returns the output lines joined with newlines.
    fn output(input: &str) -> String {
        let world = run(input.as_bytes()).expect("input should be valid");
        let lines: Vec<String> = world.robots().iter().map(|r| r.to_string()).collect();
        lines.join("\n")
    }

    #[test]
    fn sample_from_the_spec() {
        let input = "5 3\n1 1 E\nRFRFRFRF\n3 2 N\nFRRFLLFFRRFLL\n0 3 W\nLLFFFLFLFL\n";
        assert_eq!(output(input), "1 1 E\n3 3 N LOST\n2 3 S");
    }

    #[test]
    fn sample_with_blank_lines_between_robots() {
        let input = "5 3\n1 1 E\nRFRFRFRF\n\n3 2 N\nFRRFLLFFRRFLL\n\n0 3 W\nLLFFFLFLFL\n";
        assert_eq!(output(input), "1 1 E\n3 3 N LOST\n2 3 S");
    }

    #[test]
    fn several_blank_lines_and_trailing_blank_lines_are_skipped() {
        let input = "5 3\n\n\n1 1 E\nF\n  \n\t\n2 2 N\nF\n\n\n";
        assert_eq!(output(input), "2 1 E\n2 3 N");
    }

    #[test]
    fn empty_instruction_line_means_no_moves() {
        let input = "5 3\n1 1 E\n\n2 2 N\nF\n";
        assert_eq!(output(input), "1 1 E\n2 3 N");
    }

    fn error(input: &str) -> Error {
        match run(input.as_bytes()) {
            Ok(_) => panic!("expected an error for {input:?}"),
            Err(error) => error,
        }
    }

    #[test]
    fn any_whitespace_separates_fields() {
        let input = "  5 \t 3  \n1   1\tE\n  RFRFRFRF  \n";
        assert_eq!(output(input), "1 1 E");
    }

    #[test]
    fn largest_grid_is_allowed() {
        assert_eq!(output("50 50\n50 50 N\nL\n"), "50 50 W");
    }

    #[test]
    fn grid_larger_than_50_is_rejected() {
        assert!(matches!(error("51 3\n"), Error::GridTooLarge { x: 51, .. }));
    }

    #[test]
    fn instructions_must_be_fewer_than_100_characters() {
        let ok = format!("5 3\n1 1 N\n{}\n", "L".repeat(99));
        assert_eq!(output(&ok), "1 1 E");

        let too_long = format!("5 3\n1 1 N\n{}\n", "L".repeat(100));
        assert!(matches!(
            error(&too_long),
            Error::InstructionsTooLong {
                line: 3,
                length: 100,
                ..
            }
        ));
    }

    #[test]
    fn length_counts_characters_not_bytes() {
        // 50 two-byte characters: under the limit, so it fails as an unknown
        // instruction rather than as too long.
        let input = format!("5 3\n1 1 N\n{}\n", "é".repeat(50));
        assert!(matches!(
            error(&input),
            Error::UnknownInstruction { line: 3, .. }
        ));
    }

    #[test]
    fn robot_coordinate_above_50_is_an_error() {
        assert!(matches!(
            error("50 50\n51 0 W\nF\n"),
            Error::PositionTooLarge {
                line: 2,
                x: 51,
                y: 0,
                ..
            }
        ));
    }

    #[test]
    fn robot_within_50_but_outside_the_grid_is_lost() {
        assert_eq!(output("5 3\n50 50 N\nF\n"), "50 50 N LOST");
    }

    #[test]
    fn unreadable_line_reports_its_line_number() {
        let input: &[u8] = b"5 3\n1 1 E\n\xFF\n";
        let Err(Error::Read { line, .. }) = run(input) else {
            panic!("expected a read error");
        };
        assert_eq!(line, 3);
    }

    #[test]
    fn empty_input_is_an_error() {
        assert!(matches!(error(""), Error::MissingGrid));
    }

    #[test]
    fn malformed_grid_reports_line_1() {
        for bad in ["5", "5 3 1", "-5 3", "5 -3", "256 3"] {
            let input = format!("{bad}\n1 1 E\nF\n");
            assert!(
                matches!(error(&input), Error::Malformed { line: 1, .. }),
                "{bad:?} should be rejected on line 1"
            );
        }
    }

    #[test]
    fn malformed_position_reports_its_line() {
        for bad in ["1 1", "1 1 X", "1 1 e", "-1 1 N", "300 1 N", "1 1 N extra"] {
            let input = format!("5 3\n\n{bad}\nF\n");
            assert!(
                matches!(error(&input), Error::Malformed { line: 3, .. }),
                "{bad:?} should be rejected on line 3"
            );
        }
    }

    #[test]
    fn missing_instruction_line_is_an_error() {
        assert!(matches!(
            error("5 3\n1 1 E"),
            Error::MissingInstructions {
                line: 3,
                position_line: 2
            }
        ));
    }

    #[test]
    fn unknown_instruction_reports_its_line_and_letter() {
        let Error::UnknownInstruction { line, instruction } = error("5 3\n1 1 E\nFFX\n") else {
            panic!("expected UnknownInstruction");
        };
        assert_eq!((line, instruction.as_str()), (3, "X"));
    }

    #[test]
    fn space_inside_instructions_is_an_unknown_instruction() {
        assert!(matches!(
            error("5 3\n1 1 E\nFF RR\n"),
            Error::UnknownInstruction { line: 3, .. }
        ));
    }
}
