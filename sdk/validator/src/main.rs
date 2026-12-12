//! `skycord-validate <dir>...` – exits non-zero if any package is invalid.

use skycord_sdk::package::validate_dir;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let dirs: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if dirs.is_empty() {
        eprintln!("usage: skycord-validate <extension-dir>...");
        return ExitCode::from(2);
    }
    let mut failed = 0;
    for dir in &dirs {
        match validate_dir(dir) {
            Ok(pkg) => {
                let m = pkg.manifest.meta();
                println!(
                    "ok    {:?} {} {} ({})",
                    pkg.manifest.kind(),
                    m.id,
                    m.version,
                    dir.display()
                );
            }
            Err(issues) => {
                failed += 1;
                println!("FAIL  {}", dir.display());
                for i in issues {
                    println!("      - {i}");
                }
            }
        }
    }
    println!("\n{} checked, {} failed", dirs.len(), failed);
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
