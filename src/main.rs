use std::{error::Error, fs, path::PathBuf};
use clap::Parser;

/// [CH]aracter [H]elper: program for outputting unicode characters of a file
#[derive(Parser, Debug)]
#[clap(version)]
struct Cli {
    path: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let contents = fs::read_to_string(cli.path)?;

    for ch in contents.chars() {
        println!("0x{:5x} - {}", ch as u32, ch);
    }

    Ok(())
}
