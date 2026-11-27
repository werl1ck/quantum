mod console_ui;
mod service;

use crate::console_ui::console_ui;
use crate::service::ollama_starting;

#[tokio::main]
async fn main() {
    if let Err(error) = ollama_starting().await {
        eprintln!("ERROR: {}", error);
    } else {
        console_ui();
    };
}