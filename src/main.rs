pub mod mods;
use std::process;

use crate::mods::fileio::*;

fn main() {
    println!("Input file: {:?}", input_file_path());
    println!("Loaded:\n");

    let (table_size, table_map) = match load_data(input_file_path()) {
        Ok((n, map)) => (n, map),
        Err(err) => {
            // Prints the clean message defined by `#[error(...)]` in LoadError
            eprintln!("Error loading puzzle file: {err}");
            process::exit(1);
        }
    };

    print_tables(table_size, &table_map);
}
