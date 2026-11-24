use arboard::Clipboard;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

pub async fn correct_text(text: String, client: &Client) -> Result<String, String> {
    let system_prompt = r#"
    You are a Russian language proofreader.
    Correct spelling, grammar, punctuation, capitalization, and typos in the user's text.
    Preserve the original meaning, wording, tone, and sentence structure.
    Do not paraphrase, rewrite, add information, or make stylistic improvements.
    Use only standard keyboard characters.
    Do not introduce em dashes (—), en dashes (–), decorative quotation marks, unusual Unicode symbols, or special brackets.
    Use a regular hyphen (-) where appropriate.
    Return only the corrected text without explanations or comments.
    If the text is already correct, return it unchanged.
    "#;
    let full_prompt = format!("{}\n\nТекст: {}", system_prompt, text);

    let request = OllamaRequest {
        model: "qwen2.5:1.5b".to_string(),
        prompt: full_prompt,
        stream: false,
    };

    let response = client
        .post("http://127.0.0.1:11434/api/generate")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("{}", e))?
        .error_for_status()
        .map_err(|e| format!("{}", e))?;

    let ollama_response: OllamaResponse = response
        .json()
        .await
        .map_err(|e| format!("{}", e))?;

    Ok(ollama_response.response.trim().to_string())
}

fn get_clipboard_text() -> Result<String, Box<dyn std::error::Error>> {
    let mut clipboard = Clipboard::new()?;
    let text = clipboard.get_text()?;
    println!("{}", text);
    Ok(text)
}

fn set_clipboard_text(text: String) -> Result<(), Box<dyn std::error::Error>> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}

fn hotkey() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let runtime = tokio::runtime::Runtime::new()?;

    let manager = GlobalHotKeyManager::new()?;

    let hotkey = HotKey::new(
        Some(Modifiers::CONTROL),
        Code::F6
    );

    manager.register(hotkey)?;

    let receiver = GlobalHotKeyEvent::receiver();

    loop {
        if let Ok(event) = receiver.recv() {
            if event.id == hotkey.id && event.state == HotKeyState::Pressed {
                let text = match get_clipboard_text() {
                    Ok(text) => text,
                    Err(e) => {
                        eprintln!("Clipboard error: {}", e);
                        continue;
                    }
                };

                let corrected = runtime.block_on(correct_text(text, &client))
                    .map_err(std::io::Error::other)?;

                set_clipboard_text(corrected)?;
            }
        }
    }
}