use std::process::Command;

const COMMAND_LLM: &str = "ollama";
pub fn console_ui() {
    let mut llm_model: String = String::new();
    loop {
        println!("\
           | QUANTUM |
[1] Start LLM
[2] Download LLM
        ");

        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim() {
            "exit" | "quit" |"n" => break,
            "1" => {
                if llm_model.is_empty() {
                    println!("No LLM model found");
                } else {
                    let _ = Command::new(COMMAND_LLM)
                        .args(["run", &llm_model])
                        .status();
                }
            },
            "2" => {
                if let Some(model) = downloading_llm() {
                    llm_model = model;
                }
            }
            _ => panic!(),
        };
    }
}

fn downloading_llm() -> Option<String> {
    println!("
        Enter llm model for downloading LLM.\
        \nRecommended: llama3.2 and qwen2.5:1.5b
    ");

    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let result = match input.trim() {
        "llama3.2" => {
            let command = Command::new(COMMAND_LLM)
                .args(["pull", "llama3.2"])
                .status();

            Some("llama3.2".to_string())
        }
        "qwen2.5" => {
            let command = Command::new(COMMAND_LLM)
                .args(["pull", "qwen2.5:1.5b"])
                .status();

            Some("qwen2.5".to_string())
        }
        _ => None,
    };

    Some(result)?
}