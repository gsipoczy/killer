
use thiserror::Error;

/// minumum and maximum size of the play table (n x n)
pub const MAX_SIZE: usize = 25;
pub const MIN_SIZE: usize = 2;

///Fixed 24x24 grid where only the top-left `n x n` region is populated.
pub type Table = [[char; MAX_SIZE]; MAX_SIZE];

/// Input errors
#[derive(Error, Debug)]
pub enum LoadError {
    #[error("Failed to read file from disk: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to parse YAML format: {0}")]
    YamlParse(#[from] serde_yml::Error),

    #[error("YAML file contains no tables (empty map)")]
    EmptyFile,

    #[error("Table '{key}' has invalid dimension {size} (must be between {MIN_SIZE} and {MAX_SIZE})")]
    DimensionOutOfBounds { key: String, size: usize },

    #[error("Table '{key}' row {row_idx} has length {actual}, expected {expected}")]
    NonSquareRow {
        key: String,
        row_idx: usize,
        actual: usize,
        expected: usize,
    },

    #[error("Table '{key}' has size {actual}, which does not match the file's established size {expected}")]
    InconsistentTableSizes {
        key: String,
        actual: usize,
        expected: usize,
    },

    #[error("Table '{key}' contains invalid character '{ch}' at row {row}, col {col} (allowed: 'a'..='z', '_')")]
    InvalidCharacter {
        key: String,
        row: usize,
        col: usize,
        ch: char,
    },
}    