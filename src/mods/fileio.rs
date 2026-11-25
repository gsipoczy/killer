use std::env;
use std::path::PathBuf;

pub fn app_base_dir() -> PathBuf {
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn input_file_path() -> PathBuf {
    let base = app_base_dir();
    let file_path = base.join("killer.yaml");
    file_path
}