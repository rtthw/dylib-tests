
pub use std::path::{Path, PathBuf};

pub use anyhow::{bail, ensure, Result};

pub const WORKSPACE_DIR: &str = env!("WORKSPACE_DIR");
pub const TARGET_DIR: &str = env!("TARGET_DIR");

pub fn workspace_dir_path() -> PathBuf {
    PathBuf::from(WORKSPACE_DIR)
}

pub fn target_dir_path() -> PathBuf {
    PathBuf::from(TARGET_DIR)
}

#[derive(Debug)]
pub struct Data {
    pub name: &'static str,
    pub text: String,
}
