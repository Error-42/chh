use clap::Parser;
use std::{error::Error, fs, path::PathBuf};

/// [CH]aracter [H]elper: program for outputting unicode characters of a string
#[derive(Parser, Debug)]
#[clap(version)]
struct Cli {
    /// Read from file instead of stdin
    path: Option<PathBuf>,
}

fn output(contents: &str) {
    for ch in contents.chars() {
        println!("0x{:5x} - {}", ch as u32, ch);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.path {
        Some(path) => output(&fs::read_to_string(path)?),
        None => loop {
            let mut ln = String::new();
            std::io::stdin().read_line(&mut ln)?;
            output(&ln);
        },
    };

    Ok(())
}
