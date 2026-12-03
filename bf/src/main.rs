mod reference;

use reference::{parse, run};
use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

#[derive(Debug, Parser)]
#[command(name = "bf", version, about = "A Brainfuck interpreter.")]
struct Cli {
    /// Brainfuck program to run.
    #[arg(value_name = "PATH")]
    program: PathBuf,

    /// Print how long the program took to stderr.
    #[arg(short, long)]
    time: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let src = match std::fs::read_to_string(&cli.program) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("error: {}: {e}", cli.program.display());
            return ExitCode::FAILURE;
        }
    };

    let ops = match parse(&src) {
        Ok(ops) => ops,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    let start = Instant::now();
    let (mut pointer, mut tape) = (0usize, [0u8; 30_000]);
    run(&ops, &mut tape, &mut pointer);

    if cli.time {
        eprintln!("took {:.2?}", start.elapsed());
    }
    ExitCode::SUCCESS
}
