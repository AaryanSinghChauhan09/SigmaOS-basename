// SPDX-License-Identifier: GPL-3.0-or-later
//! basename — thin CLI entry point.
#![forbid(unsafe_code)]

use sigmaos_basename::basename;
use std::env;
use std::process::ExitCode;

const HELP: &str = "Usage: basename NAME [SUFFIX]\n       basename OPTION... NAME...\n\nPrint NAME with any leading directory components removed.\nIf specified, also remove a trailing SUFFIX.\n\nMandatory arguments to long options are mandatory for short options too.\n  --help        display this help and exit\n  --version     output version information and exit\n";

const VERSION: &str = "basename (SigmaOS) 0.1.0\nLicense GPLv3+: GNU GPL version 3 or later.\nThis is free software: you are free to change and redistribute it.\nThere is NO WARRANTY, to the extent permitted by law.\n";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut names: Vec<String> = Vec::new();
    let suffix: Option<String> = None;

    for a in &args {
        match a.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "--version" | "-v" => {
                print!("{VERSION}");
                return ExitCode::SUCCESS;
            }
            _ if a.starts_with('-') && a.len() > 1 && names.is_empty() && suffix.is_none() => {
                eprintln!("basename: invalid option -- '{}'", &a[1..2]);
                eprintln!("Try 'basename --help' for more information.");
                return ExitCode::from(1);
            }
            _ => names.push(a.clone()),
        }
    }

    match names.len() {
        0 => {
            eprintln!("basename: missing operand");
            eprintln!("Try 'basename --help' for more information.");
            ExitCode::from(1)
        }
        1 => {
            println!("{}", basename(&names[0], None));
            ExitCode::SUCCESS
        }
        2 => {
            println!("{}", basename(&names[0], Some(&names[1])));
            ExitCode::SUCCESS
        }
        _ => {
            // GNU basename accepts multiple operands only with --help-like
            // multi-arg form? Actually GNU: basename NAME [SUFFIX] — extra
            // args are an error.
            eprintln!("basename: extra operand '{}'", names[2]);
            eprintln!("Try 'basename --help' for more information.");
            ExitCode::from(1)
        }
    }
}
