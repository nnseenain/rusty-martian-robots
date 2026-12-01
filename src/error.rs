use std::io;

/// Everything that can go wrong reading the input. Line numbers start at 1.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("usage: rusty-martian-robots <input-file>")]
    Usage,

    #[error("could not open {path}: {source}")]
    OpenFile { path: String, source: io::Error },

    #[error("could not read input: {0}")]
    Read(#[from] io::Error),

    #[error("input is empty: expected the grid size on line 1")]
    MissingGrid,

    #[error("line {line}: expected {expected}, found {found:?}")]
    Malformed {
        line: usize,
        expected: &'static str,
        found: String,
    },

    #[error("line 1: grid size {x} {y} is too big (the maximum coordinate is {max})")]
    GridTooLarge { x: u8, y: u8, max: u8 },

    #[error("line {line}: expected the instructions for the robot on line {position_line}")]
    MissingInstructions { line: usize, position_line: usize },

    #[error("line {line}: instructions must be fewer than {max} characters, found {length}")]
    InstructionsTooLong {
        line: usize,
        length: usize,
        max: usize,
    },

    #[error("line {line}: unknown instruction {instruction:?}")]
    UnknownInstruction { line: usize, instruction: String },
}
