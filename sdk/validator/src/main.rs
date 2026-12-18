//! `skycord-validate [--strict] <dir>...` – exits non-zero if any package is
//! invalid. Themes also get a contrast report; with `--strict`, a text colour
//! below 3:1 (hard to read) counts as a failure.

use skycord_sdk::package::{validate_dir, Manifest};
use skycord_sdk::palette::Level;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut strict = false;
    let dirs: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .filter(|a| {
            if a == "--strict" {
                strict = true;
                false
            } else {
                true
            }
        })
        .map(PathBuf::from)
        .collect();
    if dirs.is_empty() {
        eprintln!("usage: skycord-validate [--strict] <extension-dir>...");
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
                if let Manifest::Theme(t) = &pkg.manifest {
                    let d = t.analyze();
                    for c in d.checks.iter().filter(|c| c.level != Level::Ok) {
                        println!(
                            "      {} contrast {}: {} on {} = {:.2}:1 (target {}:1){}",
                            if c.level == Level::Fail {
                                "FAIL"
                            } else {
                                "warn"
                            },
                            c.id,
                            c.foreground,
                            c.backgrounds.join(", "),
                            c.ratio,
                            c.target,
                            c.corrected
                                .as_deref()
                                .map(|x| format!(", Skycord uses {x}"))
                                .unwrap_or_default()
                        );
                    }
                    if d.appearance_mismatch {
                        println!(
                            "      warn  \"appearance\" does not match the background brightness"
                        );
                    }
                    if strict && d.worst() == Level::Fail {
                        failed += 1;
                    }
                }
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
