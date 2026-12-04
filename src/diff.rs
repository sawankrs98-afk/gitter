
//! Compares two text strings and prints their changed lines.

// Bring in imara-diff's line splitter, input type, diff type, and algorithm.
use imara_diff::{Algorithm, Diff, InternedInput, sources::lines};

// Borrow text from any source, then print the lines that changed.
pub fn show_diff(old: &str, new: &str) {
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
            // Trim the existing line ending because println! adds one.
            println!("-{}", line.trim_end_matches(['\r', '\n']));
        }

        // Visit each added line's index in the new file.
        for index in hunk.after {
            // Look up the token in the new file's sequence.
            let token = input.after[index as usize];
            // The same token table holds text from both files.
            let line = input.interner[token];
            // Print a plus sign, then the line and a newline.
            println!("+{}", line.trim_end_matches(['\r', '\n']));
        }
    }
}
