use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn prints_empty_line_when_no_args() -> TestResult {
    let mut cmd = Command::cargo_bin("echor")?;

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\n"));

    Ok(())
}

#[test]
fn prints_nothing_when_no_args_and_n_flag_provided() -> TestResult {
    let mut cmd = Command::cargo_bin("echor")?;

    cmd.arg("-n").assert().success().stdout("");

    Ok(())
}

#[test]
fn echos_the_input_with_newline() -> TestResult {
    let mut cmd = Command::cargo_bin("echor")?;

    cmd.arg("hello").assert().success().stdout("hello\n");

    Ok(())
}

#[test]
fn echos_the_input_without_newline_when_n_option_is_set() -> TestResult {
    let mut cmd = Command::cargo_bin("echor")?;

    cmd.arg("-n")
        .arg("hello")
        .assert()
        .success()
        .stdout("hello");

    Ok(())
}

fn run(args: &[&str], expected_file: &str) -> TestResult {
    let expected = fs::read_to_string(expected_file)?;

    let mut cmd = Command::cargo_bin("echor")?;

    cmd.args(args).assert().success().stdout(expected);

    Ok(())
}

#[test]
fn hello1() -> TestResult {
    run(&["Hello there"], "tests/expected/hello1.txt")
}

#[test]
fn hello2() -> TestResult {
    run(&["Hello", "there"], "tests/expected/hello2.txt")
}

#[test]
fn hello1_no_newline() -> TestResult {
    run(&["Hello there", "-n"], "tests/expected/hello1.n.txt")
}

#[test]
fn hello2_no_newline() -> TestResult {
    run(&["-n", "Hello", "there"], "tests/expected/hello2.n.txt")
}
