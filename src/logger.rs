use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use crate::service::current_time as time;

const PREFIX: &str = "Logger:";
pub const DIRECTORY: &str = "qua_logger";
pub const LOG_PATH: &str = "qua_logger/latest_log.txt";
pub fn init_logger() -> io::Result<()> {
    fs::create_dir_all(DIRECTORY)?;

    if !std::path::Path::new(LOG_PATH).exists() {
        fs::write(LOG_PATH, "")?;
    }
    Ok(())
}

pub fn write_log(message: String) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_PATH)?;

    writeln!(file, "{} [{}]; {}", PREFIX, time(), message)?;
    Ok(())
}