use clap::Parser;

fn main() {
    let config = headr::Config::parse();

    if let Err(err) = headr::run(config) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
