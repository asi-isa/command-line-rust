use clap::Parser;

fn main() {
    let config = catr::Config::try_parse().unwrap_or_else(|err| err.exit());

    if let Err(err) = catr::run(config) {
        eprintln!("{}", err);
        std::process::exit(1);
    }
}
