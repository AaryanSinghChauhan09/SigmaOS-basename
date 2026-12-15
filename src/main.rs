// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `basename` port — faithful to GNU coreutils
//! basename: "+as:z" getopt (POSIX ordering), -a/-s/-z, GNU diagnostics.
#![forbid(unsafe_code)]

use sigmaos_basename::{perform_basename, quote_locale};
use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"basename".to_vec())
}

fn usage_full(p: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" NAME [SUFFIX]\n  or:  ");
    v.extend_from_slice(p);
    v.extend_from_slice(
        b" OPTION... NAME...\nPrint NAME with any leading directory components removed.\nIf specified, also remove a trailing SUFFIX.\n\nMandatory arguments to long options are mandatory for short options too.\n  -a, --multiple       support multiple arguments and treat each as a NAME\n  -s, --suffix=SUFFIX  remove a trailing SUFFIX; implies -a\n  -z, --zero           end each output line with NUL, not newline\n      --help        display this help and exit\n      --version     output version information and exit\n\nExamples:\n  ",
    );
    v.extend_from_slice(p);
    v.extend_from_slice(b" /usr/bin/sort          -> \"sort\"\n  ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" include/stdio.h .h     -> \"stdio\"\n  ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" -s .h include/stdio.h  -> \"stdio\"\n  ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" -a any/str1 any/str2   -> \"str1\" followed by \"str2\"\n\n");
    v.extend_from_slice(b"GNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n");
    if !lc_messages_is_en() {
        v.extend_from_slice(TRANSLATION_BUGS_LINE);
    }
    v.extend_from_slice(
        b"Full documentation <https://www.gnu.org/software/coreutils/basename>\nor available locally via: info '(coreutils) basename invocation'\n",
    );
    v
}

fn version() -> &'static str {
    "basename (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.extend_from_slice(p);
    out.extend_from_slice(b" --help' for more information.\n");
    out
}

fn fail_bytes(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    let _ = err.write_all(&try_help(p));
    ExitCode::from(1)
}

fn fail_str(p: &[u8], msg: &str) -> ExitCode {
    fail_bytes(p, msg.as_bytes())
}

enum LongOpt {
    Multiple,
    Suffix,
    Zero,
    Help,
    Version,
}

const LONGOPTS: [(&str, LongOpt); 5] = [
    ("multiple", LongOpt::Multiple),
    ("suffix", LongOpt::Suffix),
    ("zero", LongOpt::Zero),
    ("help", LongOpt::Help),
    ("version", LongOpt::Version),
];

fn long_takes_arg(o: &LongOpt) -> bool {
    matches!(o, LongOpt::Suffix)
}

/// Resolve a long option name (possibly an abbreviation).
/// Returns Ok((opt, attached_arg)) where attached_arg is the `=value`
/// part for options that take arguments, or Err(diagnostic bytes).
fn resolve_long(
    name: &[u8],
    eqpos: Option<usize>,
    raw: &[u8],
) -> Result<(LongOpt, Option<Vec<u8>>), Vec<u8>> {
    let has_eq = eqpos.is_some();
    if name.is_empty() {
        if has_eq {
            let mut m = Vec::new();
            m.extend_from_slice(b"option '--");
            m.extend_from_slice(raw);
            m.extend_from_slice(b"' is ambiguous; possibilities: ");
            for (i, (o, _)) in LONGOPTS.iter().enumerate() {
                if i > 0 {
                    m.push(b' ');
                }
                m.extend_from_slice(b"'--");
                m.extend_from_slice(o.as_bytes());
                m.push(b'\'');
            }
            return Err(m);
        }
        return Err(Vec::new());
    }
    let matches: Vec<&(&str, LongOpt)> = LONGOPTS
        .iter()
        .filter(|(o, _)| o.as_bytes().starts_with(name))
        .collect();
    if matches.is_empty() {
        let mut m = Vec::new();
        m.extend_from_slice(b"unrecognized option '--");
        m.extend_from_slice(raw);
        m.push(b'\'');
        return Err(m);
    }
    let chosen = if let Some(exact) = matches.iter().find(|(o, _)| o.as_bytes() == name) {
        *exact
    } else if matches.len() > 1 {
        let mut m = Vec::new();
        m.extend_from_slice(b"option '--");
        m.extend_from_slice(raw);
        m.extend_from_slice(b"' is ambiguous; possibilities: ");
        for (i, (o, _)) in matches.iter().enumerate() {
            if i > 0 {
                m.push(b' ');
            }
            m.extend_from_slice(b"'--");
            m.extend_from_slice(o.as_bytes());
            m.push(b'\'');
        }
        return Err(m);
    } else {
        matches[0]
    };
    let arg = eqpos.map(|p| raw[p + 1..].to_vec());
    if has_eq && !long_takes_arg(&chosen.1) {
        let mut m = Vec::new();
        m.extend_from_slice(b"option '--");
        m.extend_from_slice(chosen.0.as_bytes());
        m.extend_from_slice(b"' doesn't allow an argument");
        return Err(m);
    }
    Ok((
        match chosen.1 {
            LongOpt::Multiple => LongOpt::Multiple,
            LongOpt::Suffix => LongOpt::Suffix,
            LongOpt::Zero => LongOpt::Zero,
            LongOpt::Help => LongOpt::Help,
            LongOpt::Version => LongOpt::Version,
        },
        arg,
    ))
}

const TRANSLATION_BUGS_LINE: &[u8] =
    b"Report any translation bugs to <https://translationproject.org/team/>\n";

/// Whether the resolved LC_MESSAGES locale name starts with "en_", which
/// suppresses the translation-bugs line in GNU --help output
/// (coreutils emit_ancillary_info). LC_ALL > LC_MESSAGES > LANG; an
/// "en_*" locale that is not installed resolves to "C" instead.
fn lc_messages_is_en() -> bool {
    let candidate = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| "C".to_string());
    candidate.starts_with("en_") && locale_installed(&candidate)
}

fn locale_installed(name: &str) -> bool {
    use std::sync::OnceLock;
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    let list = LIST.get_or_init(|| {
        std::process::Command::new("locale")
            .arg("-a")
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    });
    let want = split_locale(name);
    list.iter()
        .map(|e| split_locale(e.trim()))
        .any(|(l, c)| l == want.0 && c == want.1)
}

fn split_locale(name: &str) -> (String, String) {
    match name.split_once('.') {
        Some((l, c)) => (l.to_string(), normalize_codeset(c)),
        None => (name.to_string(), String::new()),
    }
}

fn normalize_codeset(codeset: &str) -> String {
    codeset
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    let mut multiple = false;
    let mut suffix: Option<Vec<u8>> = None;
    let mut use_nuls = false;
    let mut operands: Vec<&[u8]> = Vec::new();

    // getopt_long "+as:z": POSIX ordering — option processing stops
    // permanently at the first non-option argument.
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a.len() < 2 || a[0] != b'-' {
            operands.extend(args[i..].iter().map(|x| x.as_slice()));
            break;
        }
        if a == b"--" {
            operands.extend(args[i + 1..].iter().map(|x| x.as_slice()));
            break;
        }
        if a[1] == b'-' {
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let name = match eqpos {
                Some(pos) => &rest[..pos],
                None => rest,
            };
            let raw = rest;
            match resolve_long(name, eqpos, raw) {
                Ok((LongOpt::Multiple, _)) => multiple = true,
                Ok((LongOpt::Suffix, arg)) => {
                    suffix = Some(match arg {
                        Some(v) => v,
                        None => {
                            i += 1;
                            if i >= args.len() {
                                let mut m = Vec::new();
                                m.extend_from_slice(b"option '--suffix' requires an argument");
                                return fail_bytes(&p, &m);
                            }
                            args[i].clone()
                        }
                    });
                    multiple = true; // -s implies -a
                }
                Ok((LongOpt::Zero, _)) => use_nuls = true,
                Ok((LongOpt::Help, _)) => {
                    let mut out = std::io::stdout().lock();
                    let _ = out.write_all(&usage_full(&p));
                    return ExitCode::SUCCESS;
                }
                Ok((LongOpt::Version, _)) => {
                    print!("{}", version());
                    return ExitCode::SUCCESS;
                }
                Err(m) if m.is_empty() => {}
                Err(m) => return fail_bytes(&p, &m),
            }
            i += 1;
            continue;
        }
        // short-option cluster, optstring "+as:z"
        let mut j = 1;
        while j < a.len() {
            match a[j] {
                b'a' => multiple = true,
                b'z' => use_nuls = true,
                b's' => {
                    // rest of cluster is the arg, else next argv
                    if j + 1 < a.len() {
                        suffix = Some(a[j + 1..].to_vec());
                    } else {
                        i += 1;
                        if i >= args.len() {
                            let mut m = Vec::new();
                            m.extend_from_slice(b"option requires an argument -- 's'");
                            return fail_bytes(&p, &m);
                        }
                        suffix = Some(args[i].clone());
                    }
                    multiple = true; // -s implies -a
                    break;
                }
                c => {
                    let mut m = Vec::new();
                    m.extend_from_slice(b"invalid option -- '");
                    m.push(c);
                    m.push(b'\'');
                    return fail_bytes(&p, &m);
                }
            }
            j += 1;
        }
        i += 1;
    }

    if operands.is_empty() {
        return fail_str(&p, "missing operand");
    }

    let term = if use_nuls { b'\0' } else { b'\n' };
    let mut out = std::io::stdout().lock();
    if multiple {
        for name in &operands {
            let r = perform_basename(name, suffix.as_deref());
            let _ = out.write_all(&r);
            let _ = out.write_all(&[term]);
        }
    } else if operands.len() > 2 {
        // extra operand argv[optind+2], quoted with locale style
        let mut m = Vec::new();
        m.extend_from_slice(b"extra operand ");
        m.extend_from_slice(&quote_locale(operands[2]));
        return fail_bytes(&p, &m);
    } else {
        let sfx = if operands.len() == 2 {
            Some(operands[1])
        } else {
            None
        };
        let r = perform_basename(operands[0], sfx);
        let _ = out.write_all(&r);
        let _ = out.write_all(&[term]);
    }
    ExitCode::SUCCESS
}
