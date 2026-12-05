mod error;

// -------------------------------------------------------------------------- //

pub use crate::error::{Error as AppError, result::Result as AppResult};

// -------------------------------------------------------------------------- //

use std::{env, process::ExitCode};

// -------------------------------------------------------------------------- //

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> AppResult<()> {
    let dir = env::current_dir()
        .map_err(|e| AppError::app_error(format!("failed to read the current directory: {e}")))?;
    println!("Hello, world! from {}", dir.display());
    Ok(())
}
