use std::process::{Command, Stdio};
use crate::service::hotkey as service;

pub const COMMAND_LLM: &str = "ollama";
pub fn console_ui() {

    let mut llm_model: String = String::new();
    let mut hotkey_started = false;

    loop {
        println!("\
           | QUANTUM |

[1] Start
[2] Download model
[3] Select model
[4] Open ollama server
[5] More information

Before using the application, check if Ollama Server is
running on your machine. If it is, please turn it off and
restart the program to avoid errors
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
                } else if !hotkey_started {
                    hotkey_started = true;
                    std::thread::spawn(move || {
                        if let Err(e) = service() {
                            eprintln!("ERROR: {}", e);
                        }
                    });
                }
            },
            "2" => {
                if let Some(model) = downloading_llm() {
                    llm_model = model;
                }
            }
            "3" => {
                println!("Your loaded models list:");

                Command::new(COMMAND_LLM)
                    .arg("list")
                    .status();

                println!("You can select any of the loaded models on your computer by their name: ");
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).expect("Failed to read line");
                let trimmed_name_model = input.trim().to_string();

                if model_is_existence(&trimmed_name_model) {
                    llm_model = trimmed_name_model;
                    println!("Selected: {}", llm_model);
                } else {
                    println!("Failed to select a model");
                }
            }
            "4" => {
                println!("Start Ollama serve? [start/no]");
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).expect("Failed to read line");
                match input.trim() {
                    "start" | "yes" => {
                        Command::new(COMMAND_LLM)
                            .arg("serve")
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                            .expect("Failed to spawn child process");
                    }
                    "no" | _ => continue,
                };
            }
            "5" => {
                println!("\
---

Hello, welcome to you dear user, glad that you are using
Quantum, but if you have any doubts or if you want to learn
more about the project, feel free to visit the Quantum
repository page. There is everything there about how to use
Quantum. Also, always ready for criticism, as well as
proposals for improving the program.
https://github.com/werl1ck

---
                ");
            }
            _ => {
                println!("Unknown command");
                continue;
            },
        };

        println!("Continue? [y/n]");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");
        match input.trim() {
            "y" | "yes" | "continue" => {
                continue;
            }
            "n" | "no" | _ => {
                break;
            }
        };
    }
}

pub fn downloading_llm() -> Option<String> {
    println!("
        Enter llm model for downloading LLM.\
        \nRecommended: llama3.2 and qwen2.5:1.5b
    ");

    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

     match input.trim() {
        "llama3.2" => {
             Command::new(COMMAND_LLM)
                .args(["pull", "llama3.2"])
                .status();

            if ollama_is_installed() {
                Some("llama3.2".to_string())
            } else {
                None
            }
        }
        "qwen2.5" => {
             Command::new(COMMAND_LLM)
                .args(["pull", "qwen2.5:1.5b"])
                .status();

            if ollama_is_installed() {
                Some("qwen2.5:1.5b".to_string())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn ollama_is_installed() -> bool {
    let output = Command::new(COMMAND_LLM)
        .arg("--version")
        .output()
        .is_ok_and(|process| process.status.success());

    output
}

pub fn model_is_existence(model: &str) -> bool {
    let output = Command::new(COMMAND_LLM)
        .arg("list")
        .output()
        .expect("Failed to execute process");

    let result = String::from_utf8_lossy(&output.stdout);

    let models = result
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .collect::<Vec<_>>();

    let exists = models.iter().any(|name| *name == model);

    exists
}