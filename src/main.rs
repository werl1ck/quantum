mod console_ui;
mod service;
mod logger;

use crate::console_ui::console_ui;
use crate::service::ollama_starting;
use crate::logger::*;

#[tokio::main]
async fn main() {
    init_logger();
    if let Err(error) = ollama_starting().await {
        eprintln!("ERROR: {}", error);
    } else {
        console_ui();
    };
}