// Integration tests for headr. Run with cargo test --test cli.
use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use std::{fs, io};

const EMPTY: &str = "./tests/inputs/empty.txt";
const ONE: &str = "./tests/inputs/one.txt";
const TWO: &str = "./tests/inputs/two.txt";
const THREE: &str = "./tests/inputs/three.txt";
const TWELVE: &str = "./tests/inputs/twelve.txt";

#[test]
fn dies_bad_bytes() {
    cargo_bin_cmd!("headr")
        .args(["-c", "abc", EMPTY])
        .assert()
        .failure()
        .stderr(contains(
            "invalid value 'abc' for '--bytes <BYTES>': invalid digit found in string",
        ));
}

#[test]
fn dies_bad_lines() {
    cargo_bin_cmd!("headr")
        .args(["-n", "abc", EMPTY])
        .assert()
        .failure()
        .stderr(contains(
            "error: invalid value 'abc' for '--lines <LINES>': invalid digit found in string",
        ));
}

#[test]
fn dies_bytes_and_lines() {
    cargo_bin_cmd!("headr")
        .args(["-n", "1", "-c", "2"])
        .assert()
        .failure()
        .stderr(contains(
            "the argument '--lines <LINES>' cannot be used with '--bytes <BYTES>'",
        ));
}

#[test]
fn skips_bad_file() -> io::Result<()> {
    let missing = "./tests/inputs/missing-headr-test.txt";
    let error = fs::File::open(missing).expect_err("test path must be missing");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);

    // Check that headr continues to the next file after reporting the error.
    let output = cargo_bin_cmd!("headr")
        .args([EMPTY, missing, ONE])
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(&format!("{missing}: {error}")), "{stderr}");
    let expected = fs::read("tests/expected/one.txt.out")?;
    assert!(!expected.is_empty());
    assert!(
        output
            .stdout
            .windows(expected.len())
            .any(|chunk| chunk == expected.as_slice()),
        "missing output from {ONE}"
    );
    Ok(())
}

// The -c option can split a UTF-8 character, so compare bytes directly.
fn check(args: &[&str], stdin: Option<&str>, expected: &str) -> io::Result<()> {
    let mut cmd = cargo_bin_cmd!("headr");
    cmd.args(args);
    if let Some(path) = stdin {
        cmd.write_stdin(fs::read(path)?);
    }
    let expected = fs::read(format!("tests/expected/{expected}"))?;
    cmd.assert().success().stdout(expected);
    Ok(())
}

// Each row becomes a separate test, so cargo test can filter by name.
macro_rules! output_test {
    ($name:ident, $args:expr, $stdin:expr, $expected:literal) => {
        #[test]
        fn $name() -> io::Result<()> {
            check(&$args, $stdin, $expected)
        }
    };
}

output_test!(empty, [EMPTY], None, "empty.txt.out");
output_test!(empty_n2, [EMPTY, "-n", "2"], None, "empty.txt.n2.out");
output_test!(empty_n4, [EMPTY, "-n", "4"], None, "empty.txt.n4.out");
output_test!(empty_c2, [EMPTY, "-c", "2"], None, "empty.txt.c2.out");
output_test!(empty_c4, [EMPTY, "-c", "4"], None, "empty.txt.c4.out");

output_test!(one, [ONE], None, "one.txt.out");
output_test!(one_n2, [ONE, "-n", "2"], None, "one.txt.n2.out");
output_test!(one_n4, [ONE, "-n", "4"], None, "one.txt.n4.out");
output_test!(one_c1, [ONE, "-c", "1"], None, "one.txt.c1.out");
output_test!(one_c2, [ONE, "-c", "2"], None, "one.txt.c2.out");
