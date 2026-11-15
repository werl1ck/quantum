use reqwest::Client;
use serde::{Deserialize, Serialize};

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

#[tokio::main]
async fn main() {
    println!("Запуск программы...");

    loop {
        println!("> ");
        let mut input = String::new();
        match std::io::stdin().read_line(&mut input) {
            Ok(_) => {},
            Err(e) => {
                eprintln!("Ошибка: {}", e);
                continue;
            }
        }
        let input = input.trim();

        if input == "exit" {
            break;
        }

        if input.is_empty() {
            continue;
        }

        println!("Обработка...");

        match correct_text(input).await {
            Ok(corrected) => {
                println!("{}", corrected);
            }
            Err(e) => {
                println!("{}", e);
            }
        }
    }
}

async fn correct_text(text: &str) -> Result<String, String> {
    let client = Client::new();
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
        .map_err(|e| format!("{}", e))?;

    let ollama_response: OllamaResponse = response
        .json()
        .await
        .map_err(|e| format!("{}", e))?;

    Ok(ollama_response.response.trim().to_string())
}