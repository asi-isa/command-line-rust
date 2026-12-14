use clap::Parser;
use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader, stdin},
};

type MyResult<T> = Result<T, Box<dyn Error>>;

/// Rust cat
#[derive(Parser, Debug)]
#[command(version)]
pub struct Config {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Number lines
    #[arg(short = 'n', long = "number", conflicts_with = "number_nonblank_lines")]
    number_lines: bool,

    /// Number nonblank lines
    #[arg(short = 'b', long = "number-nonblank")]
    number_nonblank_lines: bool,
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

pub fn run(config: Config) -> MyResult<()> {
    for filename in config.files {
        let reader = match open(&filename) {
            Ok(reader) => reader,
            Err(err) => {
                eprintln!("Failed to open {filename}: {err}");
                continue;
            }
        };

        let mut index = 0;
        for line in reader.lines() {
            let line = line?;

            let should_number =
                config.number_lines || (config.number_nonblank_lines && !line.trim().is_empty());

            if should_number {
                index += 1;
                println!("{index:>6}\t{line}");
            } else {
                println!("{line}");
            }
        }
    }

    Ok(())
}
