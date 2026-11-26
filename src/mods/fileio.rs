use std::env;
use std::path::PathBuf;
use std::collections::HashMap;
use crate::mods::globals::*;
use std::fs;

pub fn app_base_dir() -> PathBuf {
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn input_file_path() -> PathBuf {
    let base = app_base_dir();
    let file_path = base.join("killer.yaml");
    file_path
}

/// Reads a YAML file and parses its keys into a HashMap of 24x24 char tables.
/// Returns `Ok((n, map))` where `n` is the validated `n x n` dimension shared across all tables.
pub fn load_data(path: PathBuf) -> Result<(usize, HashMap<String, Table>), LoadError> {
    // 1. Read file contents
    let content = fs::read_to_string(&path)?;

    // 2. Deserialize YAML directly into a raw String -> String map.
    // Note: serde_yml automatically rejects duplicate keys in the YAML file.
    let raw_map: HashMap<String, String> = serde_yml::from_str(&content)?;

    if raw_map.is_empty() {
        return Err(LoadError::EmptyFile);
    }

    let mut result_map = HashMap::with_capacity(raw_map.len());
    let mut expected_n: Option<usize> = None;

    for (key, grid_str) in raw_map {
        // Trim trailing newlines/whitespace introduced by YAML's block scalar `|`
        let lines: Vec<&str> = grid_str.trim().lines().collect();
        let n = lines.len();

        // 3. Validate bounds: 2 <= n <= 24
        if !(MIN_SIZE..=MAX_SIZE).contains(&n) {
            return Err(LoadError::DimensionOutOfBounds { key, size: n });
        }

        // 4. Ensure all tables in the file have the exact same `n`
        match expected_n {
            Some(prev_n) if prev_n != n => {
                return Err(LoadError::InconsistentTableSizes {
                    key,
                    actual: n,
                    expected: prev_n,
                });
            }
            None => expected_n = Some(n),
            _ => {}
        }

        // Initialize the 24x24 array with a default placeholder character
        let mut table: Table = [['\0'; MAX_SIZE]; MAX_SIZE];

        for (row_idx, line) in lines.iter().enumerate() {
            // Trim trailing carriage returns (\r) in case the file has Windows CRLF endings
            let clean_line = line.trim_end();
            
            // Note: Since valid chars are strictly ASCII ('a'..='z', '_'),
            // checking `.chars().count()` guarantees character-accurate length.
            let col_count = clean_line.chars().count();
            if col_count != n {
                return Err(LoadError::NonSquareRow {
                    key,
                    row_idx,
                    actual: col_count,
                    expected: n,
                });
            }

            for (col_idx, ch) in clean_line.chars().enumerate() {
                // 5. Validate allowed character set
                if !matches!(ch, 'a'..='z' | '_') {
                    return Err(LoadError::InvalidCharacter {
                        key,
                        row: row_idx,
                        col: col_idx,
                        ch,
                    });
                }

                table[row_idx][col_idx] = ch;
            }
        }

        result_map.insert(key, table);
    }

    // Safe to unwrap because we already verified `!raw_map.is_empty()`
    Ok((expected_n.unwrap(), result_map))
}

pub fn print_tables(n: usize, tables: &HashMap<String, Table>) {
    // Sort keys so the output order is deterministic every run
    let mut keys: Vec<&String> = tables.keys().collect();
    keys.sort();

    for key in keys {
        println!("=== {} ({}x{}) ===", key, n, n);
        let table = &tables[key];
        for row in &table[..n] {
            let line: String = row[..n].iter().collect();
            println!("{line}");
        }
        println!();
    }
}