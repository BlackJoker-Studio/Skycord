//! `skycord-wat2wasm <in.wat> <out.wasm> [--check]`
//!
//! Compiles a WebAssembly text module. With `--check` it compares the result
//! with an existing .wasm file instead of writing (used in CI so committed
//! binaries always match their source).

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(input), Some(output)) = (args.first(), args.get(1)) else {
        eprintln!("usage: skycord-wat2wasm <in.wat> <out.wasm> [--check]");
        return ExitCode::from(2);
    };
    let wasm = match wat::parse_file(input) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{input}: {e}");
            return ExitCode::FAILURE;
        }
    };
    if args.iter().any(|a| a == "--check") {
        return match std::fs::read(output) {
            Ok(existing) if existing == wasm => {
                println!("ok    {output} matches {input}");
                ExitCode::SUCCESS
            }
            _ => {
                eprintln!("FAIL  {output} is out of date – rebuild it from {input}");
                ExitCode::FAILURE
            }
        };
    }
    if let Err(e) = std::fs::write(output, &wasm) {
        eprintln!("{output}: {e}");
        return ExitCode::FAILURE;
    }
    println!("wrote {output} ({} bytes)", wasm.len());
    ExitCode::SUCCESS
}
