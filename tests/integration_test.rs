use pretty_assertions::assert_eq;
use sigmaos_basename::{basename, strip_dir, strip_suffix};

#[test]
fn strips_simple_dir() {
    assert_eq!(basename("/usr/bin/cat", None), "cat");
    assert_eq!(basename("foo/bar", None), "bar");
}

#[test]
fn no_dir_returns_name() {
    assert_eq!(basename("cat", None), "cat");
}

#[test]
fn trailing_slashes_stripped() {
    assert_eq!(basename("foo/bar/", None), "bar");
    assert_eq!(basename("/", None), "/");
    assert_eq!(basename("//", None), "/");
}

#[test]
fn suffix_removed_when_stem_nonempty() {
    assert_eq!(basename("foo.tar.gz", Some(".gz")), "foo.tar");
    assert_eq!(basename("foo.c", Some(".c")), "foo");
}

#[test]
fn suffix_not_removed_when_it_would_empty() {
    assert_eq!(basename("foo", Some("foo")), "foo");
}

#[test]
fn suffix_must_match_end() {
    assert_eq!(basename("foo.c", Some(".h")), "foo.c");
}

#[test]
fn nested_path_with_suffix() {
    assert_eq!(basename("/a/b/c.txt", Some(".txt")), "c");
}

#[test]
fn strip_dir_unit() {
    assert_eq!(strip_dir("/a/b/c"), "c");
    assert_eq!(strip_dir("c"), "c");
    assert_eq!(strip_dir("/"), "/");
}

#[test]
fn strip_suffix_unit() {
    assert_eq!(strip_suffix("foo.gz", ".gz"), "foo");
    assert_eq!(strip_suffix("foo", ""), "foo");
    assert_eq!(strip_suffix("foo", "foo"), "foo");
}
