mod repository;
use std::env::args;
use std::path::PathBuf;
use std::{env, error::Error, fs};

use imara_diff::Algorithm;
use imara_diff::sources::lines;
use imara_diff::{InternedInput, Diff, sources::Lines};
fn main() -> Result<(), Box<dyn Error>>{
    // args_os because we need os specific args.
    let args = env::args_os();

    let paths : Vec<PathBuf> = args.skip(1).map(|arg|PathBuf::from(arg)).collect();

    let (old, new) = match paths.len() {
        1 => repository::read_versions(&paths[0])?,

        2 => {
            let old = fs::read_to_string(&paths[0])?;
            let new = fs::read_to_string(&paths[1])?;
            (old, new)
        }
        
        _ => {
            return Err("This program needs either 1 git tracked file or 2 file names to compute the diff.".into());
        }
    };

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
