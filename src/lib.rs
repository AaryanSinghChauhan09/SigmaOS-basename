//! basename — strip directory prefix and optional suffix.
//!
//! Semantics follow POSIX/GNU basename:
//! - With no SUFFIX, strip the directory portion of each NAME.
//! - With SUFFIX, additionally remove a trailing SUFFIX if present.
//! - Multiple operands are processed in order.
//! - A trailing `/` sequence is stripped before processing, except that
//!   stripping must not turn a non-empty path into the empty string
//!   ("/" stays "/", "//" collapses per basename rules below).

#![forbid(unsafe_code)]

/// Remove trailing slashes, but never produce an empty result from a
/// non-empty input (a path of only slashes reduces to "/").
fn strip_trailing_slashes(s: &str) -> &str {
    let t = s.trim_end_matches('/');
    if t.is_empty() && !s.is_empty() {
        "/"
    } else {
        t
    }
}

/// Strip the directory portion: everything up to and including the last '/'.
pub fn strip_dir(name: &str) -> &str {
    let s = strip_trailing_slashes(name);
    match s.rfind('/') {
        Some(i) => {
            let rest = &s[i + 1..];
            if rest.is_empty() {
                "/"
            } else {
                rest
            }
        }
        None => s,
    }
}

/// Remove a trailing suffix if the remaining stem is non-empty.
/// GNU rule: the suffix is removed only if what remains is non-empty
/// (i.e. basename "foo" "foo" yields "foo", not "").
pub fn strip_suffix<'a>(stem: &'a str, suffix: &str) -> &'a str {
    if suffix.is_empty() {
        return stem;
    }
    if stem.len() > suffix.len() && stem.ends_with(suffix) {
        &stem[..stem.len() - suffix.len()]
    } else {
        stem
    }
}

/// Compute basename(NAME[, SUFFIX]).
pub fn basename(name: &str, suffix: Option<&str>) -> String {
    let stem = strip_dir(name);
    match suffix {
        Some(s) => strip_suffix(stem, s).to_string(),
        None => stem.to_string(),
    }
}
