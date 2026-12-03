mod repository;
use std::{env, error::Error, fs};

use imara_diff::Algorithm;
use imara_diff::sources::lines;
use imara_diff::{InternedInput, Diff, sources::Lines};
fn main() -> Result<(), Box<dyn Error>>{
    let paths : Vec<_> = env::args_os().skip(1).collect();
    // if(paths.len() < 2){
    //     eprintln!("exactly two filenames are required.");
    // }
    let [old_path, new_path] = paths.as_slice() else {
        return Err("exactly two filenames are required.".into());
    };

    // now we have the two file paths
    let old = fs::read_to_string(old_path)?;
    let new = fs::read_to_string(new_path)?;
    show_diff(&old, &new);
    Ok(())
}

fn show_diff(old : &str, new : &str) {
    let input = InternedInput::new(lines(old), lines(new));
    let diff = Diff::compute(Algorithm::Histogram, &input);

    for hunk in diff.hunks() {
        for index in hunk.before {
            let token = input.before[index as usize];
            let line = input.interner[token];
            println!("-{}", line.trim_end_matches(['\r', '\n']));
        }
        for index in hunk.after {
            let token = input.after[index as usize];
            let line = input.interner[token];
            println!("+{}", line.trim_end_matches(['\r', '\n']));
        }
    }
} 
