mod commands;

use clap::Parser;
use std::path::PathBuf;

use crate::commands::{count_bytes, count_chars, count_lines, count_words};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Output the number of bytes in a file
    #[arg(short, long)]
    bytes: bool,

    /// Output the number of characters in a file
    #[arg(short, long)]
    chars: bool,

    /// Output the number of lines in a file
    #[arg(short, long)]
    lines: bool,

    /// Output the number of words in a file
    #[arg(short, long)]
    words: bool,

    /// Path to the file to read
    #[arg(short, long)]
    path: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();

    println!("{:?}:", args.path);
    if args.bytes {
        println!("- bytes: {}", count_bytes(&args.path)?);
    }
    if args.chars {
        println!("- chars: {}", count_chars(&args.path)?);
    }
    if args.lines {
        println!("- lines: {}", count_lines(&args.path)?);
    }
    if args.words {
        println!("- words: {}", count_words(&args.path)?);
    }

    Ok(())
}
