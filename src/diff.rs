//! Compares two text strings and prints their changed lines.

// Bring in imara-diff's line splitter, input type, diff type, and algorithm.
use imara_diff::{Algorithm, Diff, InternedInput, sources::lines};

pub fn text_versions<'a>(old: &'a [u8], new: &'a [u8]) -> Option<(&'a str, &'a str)> {
    if old.contains(&0) || new.contains(&0) {
        return None;
    }
    let old = std::str::from_utf8(old).ok()?;
    let new = std::str::from_utf8(new).ok()?;
    Some((old, new))
}

pub fn show_diff(old: &[u8], new: &[u8]) {
    if let Some((old, new)) = text_versions(old, new) {
        for_each_changed_line(old, new, |sign, _, line| println!("{sign}{line}"));
    } else if old != new {
        println!("Binary or non-UTF-8 files differ");
    }
}

pub fn for_each_changed_line(old: &str, new: &str, mut show_line: impl FnMut(char, u32, &str)) {
    // Split both texts into lines and give identical lines the same token.
    let input = InternedInput::new(lines(old), lines(new));

    // Histogram finds the ranges of lines that changed.
    let diff = Diff::compute(Algorithm::Histogram, &input);

    // Visit each hunk, which is one group of neighboring changes.
    for hunk in diff.hunks() {
        // Visit each removed line's index in the old file.
        for index in hunk.before {
            // Convert to usize because Rust sequences use usize for indexing.
            let token = input.before[index as usize];
            // Use the token to look up the original line.
            let line = input.interner[token];
            show_line('-', index + 1, line.trim_end_matches(['\r', '\n']));
        }

        // Visit each added line's index in the new file.
        for index in hunk.after {
            // Look up the token in the new file's sequence.
            let token = input.after[index as usize];
            // The same token table holds text from both files.
            let line = input.interner[token];
            show_line('+', index + 1, line.trim_end_matches(['\r', '\n']));
        }
    }
}
