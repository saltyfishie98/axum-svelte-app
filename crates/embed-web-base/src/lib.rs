use std::path::PathBuf;

mod server;

pub mod audit;
pub mod cli;
pub mod config;
pub mod database;
pub mod tracing;

pub use config::app::*;
pub use server::{AppContext, router};

pub use uuid;

pub(crate) fn app_dir() -> PathBuf {
    std::env::current_exe()
        .expect("failed to get binary location!")
        .parent()
        .expect("executable has no parent directory")
        .to_path_buf()
}
