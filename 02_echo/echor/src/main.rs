use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    about = "Rust echo", 
    author = "Ali Soner Inceoglu", 
    version,
    long_about = None
)]
struct Args {
    #[arg(value_name = "TEXT", help = "Input text", num_args = 1..)]
    text: Vec<String>,

    #[arg(short = 'n', help = "Do not print newline")]
    omit_newline: bool,
}

fn main() {
    let Args { text, omit_newline } = Args::parse();

    let ending = if omit_newline { "" } else { "\n" };

    print!("{}{}", text.join(" "), ending);
}
