// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `basename` port.

use pretty_assertions::assert_eq;
use sigmaos_basename::{base_name, perform_basename, strip_trailing_slashes};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};

fn our_basename(args: &[&[u8]]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_basename"));
    c.arg0("basename");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn gnu_basename(args: &[&[u8]]) -> Output {
    let mut c = Command::new("basename");
    c.arg0("basename");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

#[test]
fn strips_directory() {
    assert_eq!(perform_basename(b"/usr/bin/sort", None), b"sort");
    assert_eq!(perform_basename(b"a/b/c", None), b"c");
    assert_eq!(perform_basename(b"foo", None), b"foo");
}

#[test]
fn trailing_slashes() {
    assert_eq!(perform_basename(b"a/b/", None), b"b");
    assert_eq!(perform_basename(b"/", None), b"/");
    assert_eq!(perform_basename(b"//", None), b"/");
    assert_eq!(perform_basename(b"a/", None), b"a");
}

#[test]
fn suffix_rules() {
    assert_eq!(perform_basename(b"a/b.h", Some(b".h")), b"b");
    // Suffix is not stripped when it would empty the name.
    assert_eq!(perform_basename(b"foo", Some(b"foo")), b"foo");
    assert_eq!(perform_basename(b"ab", Some(b"ab")), b"ab");
    // Absolute paths never get suffix stripping.
    assert_eq!(perform_basename(b"/a", Some(b"a")), b"a");
    assert_eq!(perform_basename(b"/a/b", Some(b"b")), b"b");
    // Empty suffix is a no-op.
    assert_eq!(perform_basename(b"foo", Some(b"")), b"foo");
}

#[test]
fn base_name_keeps_one_trailing_slash() {
    assert_eq!(base_name(b"a/b//"), b"b/");
    assert_eq!(base_name(b"//"), b"/");
    assert_eq!(base_name(b""), b"");
    let mut v = base_name(b"a/b//");
    assert!(strip_trailing_slashes(&mut v));
    assert_eq!(v, b"b");
}

#[test]
fn non_utf8_names() {
    assert_eq!(perform_basename(b"a/\xff\xfe", None), b"\xff\xfe");
    assert_eq!(perform_basename(b"\xff", None), b"\xff");
}

#[test]
fn gnu_parity_operands() {
    for args in [
        &[b"a/b/c".as_slice()][..],
        &[b"a/b".as_slice(), b".b".as_slice()][..],
        &[b"-a".as_slice(), b"x/y".as_slice(), b"z/w".as_slice()][..],
        &[
            b"-s".as_slice(),
            b".h".as_slice(),
            b"a/b.h".as_slice(),
            b"c/d.h".as_slice(),
        ][..],
        &[b"-z".as_slice(), b"a/b".as_slice()][..],
        &[b"--".as_slice(), b"-a".as_slice(), b"b".as_slice()][..],
        &[b"-".as_slice()][..],
        &[b"".as_slice()][..],
    ] {
        let ours = our_basename(args);
        let gnu = gnu_basename(args);
        assert_eq!(ours.status.code(), gnu.status.code(), "rc for {args:?}");
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {args:?}");
        assert_eq!(ours.stderr, gnu.stderr, "stderr for {args:?}");
    }
}

#[test]
fn gnu_parity_diagnostics() {
    for args in [
        &[b"a".as_slice(), b"b".as_slice(), b"c".as_slice()][..],
        &[b"-x".as_slice()][..],
        &[b"--bogus".as_slice()][..],
        &[b"--zero=x".as_slice()][..],
        &[b"--=x".as_slice()][..],
        &[b"-s".as_slice()][..],
        &[b"--suffix".as_slice()][..],
        &[][..],
    ] {
        let ours = our_basename(args);
        let gnu = gnu_basename(args);
        assert_eq!(ours.status.code(), gnu.status.code(), "rc for {args:?}");
        assert_eq!(ours.stderr, gnu.stderr, "stderr for {args:?}");
    }
}

#[test]
fn help_and_version_parity() {
    for opt in [&b"--help"[..], &b"--version"[..], &b"--h"[..], &b"--v"[..]] {
        let ours = our_basename(&[opt]);
        let gnu = gnu_basename(&[opt]);
        assert_eq!(ours.status.code(), gnu.status.code());
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {opt:?}");
    }
}
