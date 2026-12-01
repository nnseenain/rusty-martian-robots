//! Runs the real executable, as a user would.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rusty-martian-robots"))
        .args(args)
        .output()
        .expect("binary should run")
}

#[test]
fn sample_from_the_spec_gives_its_output() {
    let output = run(&["tests/data/sample.txt"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "1 1 E\n3 3 N LOST\n2 3 S\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn malformed_input_fails_with_line_number_and_no_output() {
    let output = run(&["tests/data/malformed.txt"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty(), "no partial output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.starts_with("Error: line 4: "),
        "stderr was: {stderr}"
    );
}

#[test]
fn missing_argument_prints_usage() {
    let output = run(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("Error: usage:"));
}
