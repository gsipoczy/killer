pub mod mods;
use std::process;

use crate::mods::fileio::*;
use crate::mods::globals::*;

fn main() {
    println!("Input file: {:?}", input_file_path());
    println!("Loaded:\n");

    let (game_size, locations, clues) = match load_data(input_file_path()) {
        Ok((n, loc, clu)) => (n, loc, clu),
        Err(err) => {
            // Prints the clean message defined by `#[error(...)]` in LoadError
            eprintln!("Error loading puzzle file: {err}");
            process::exit(1);
        }
    };

    print_tables(game_size, &locations, &clues);
}
