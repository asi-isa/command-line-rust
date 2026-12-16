use clap::Parser;
use std::{
    error::Error,
    fs::File,
    io::{self, BufRead, BufReader, Read, stdin},
};

type MyResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// Rust head
#[derive(Parser, Debug)]
#[command(version)]
pub struct Config {
    /// Input file(s)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// Number lines
    #[arg(
        short = 'n',
        long = "lines",
        default_value_t = 10,
        conflicts_with = "bytes",
        value_parser = parse_to_positive_int,
    )]
    lines: usize,

    /// Number bytes
    #[arg(short = 'c', long = "bytes", value_parser = parse_to_positive_int)]
    bytes: Option<usize>,
}

fn open(path: &str) -> MyResult<Box<dyn BufRead>> {
    match path {
        "-" => Ok(Box::new(BufReader::new(stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(path)?))),
    }
}

pub fn run(config: Config) -> MyResult<()> {
    let has_multiple_files = config.files.len() > 1;

    for (file_index, file_path) in config.files.iter().enumerate() {
        let is_not_last_file = file_index != config.files.len() - 1;

        let mut file_reader = match open(&file_path) {
            Ok(file_reader) => file_reader,
            Err(err) => {
                eprintln!("{file_path}: {err}");
                continue;
            }
        };

        if has_multiple_files {
            println!("==> {} <==", &file_path);
        }

        // Pattern matching to see if byte-limit is set
        if let Some(byte_limit) = config.bytes {
            /* Version 1
                / Buffer for the bytes that will be read from the file_reader
                let mut byte_buffer = vec![0; byte_limit];
                / Read up to 'byte_limit' bytes from the underlying file into the 'byte_buffer'
                / NUMBER of bytes read
                let bytes_read = file_reader.take(byte_limit as u64).read(&mut byte_buffer)?;
                / use from_utf_8_lossy to deal when a character is formed of more then 1 byte and when tried to "slice" into it
                / For example:
                /  the Umlaut Ä needs 2 bytes [0xC3 0x84]|[195, 132] to be saved and represented using the UTF-8 encoding because its Unicode point is U+00C4 (196 in decimal) (which would normally fit into 8-bits(255) but since Unicode uses certain bits to indicate how many bytes belong to a characterit can not use all the 8 bits to represent/save the number i.e. information.)
                /  That means if someone tries to read just 1 byte of the character then that byte can not be correctly represented by a String which uses UTF-8 encoding.
                print!("{}", String::from_utf8_lossy(&byte_buffer[..bytes_read]));
            */

            /* Version 2
               / ACTUAL bytes read
               / The partial-type-annotation Result<Vec<_>, _> is needed because otherwise the compiler would assume a slice as the type which has an unknown size at compile time
               / the turbo-fish could have been used as well ...collect::<Result<Vec<_>, _>>()
               let bytes_read: Result<Vec<_>, _> = file_reader.bytes().take(byte_limit).collect();
               print!("{}", String::from_utf8_lossy(&bytes_read?));
               / Version 2.1
               / Write to  stdout without string conversion
               stdout().write_all(&bytes_read?)?;
            */

            // Version 3
            // Rust already provides io::copy() for copying bytes between a reader and a writer.
            io::copy(&mut file_reader.take(byte_limit as u64), &mut io::stdout())?;
        } else {
            /* Version 1
               / lines() removes the newline byte 0xA|0xD|0x from each "line"
                for line in reader.lines().take(config.lines) {
                    println!("{}", line?);
               }
            */

            // Version 2
            // read_line() preserves the newline delimiter
            let mut string_buffer = String::new();
            for _ in 0..config.lines {
                // This function (read_line) will read bytes from the underlying stream until the newline delimiter (the 0xA byte) or EOF is found. Once found, all bytes up to, and including, the delimiter (if found) will be appended to buf.
                let bytes_read = file_reader.read_line(&mut string_buffer)?;
                if bytes_read == 0 {
                    break;
                }
                print!("{}", string_buffer);
                string_buffer.clear();
            }
        }

        if is_not_last_file {
            println!();
        }
    }

    Ok(())
}

fn parse_to_positive_int(val: &str) -> MyResult<usize> {
    let parsed = val.parse::<usize>()?;

    if parsed < 1 {
        return Err("Number must be greater then 0".into());
    }

    Ok(parsed)
}

#[test]
fn test_parse_usize() {
    let res = parse_to_positive_int("3");
    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 3);

    let res = parse_to_positive_int("0");
    assert!(res.is_err());

    let res = parse_to_positive_int("-1");
    assert!(res.is_err());

    let res = parse_to_positive_int("foo");
    assert!(res.is_err());
}
