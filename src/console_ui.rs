use std::process::Command;
use crate::service::{hotkey as service, current_time as time};

pub const COMMAND_LLM: &str = "ollama";
pub fn console_ui() {

    let mut llm_model: String = String::new();

    loop {
        println!("\
           | QUANTUM |

[1] Start
[2] Download model
[3] Select model
[4] Auto select model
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
            "1" => {
                if llm_model.is_empty() {
                    println!("No LLM model found");
                } else {
                    let model = llm_model.clone();

                    let handle = std::thread::spawn(move || {
                        service(model)
                    });

                    match handle.join() {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => eprintln!("ERROR: {}", e),
                        Err(_) => eprintln!("Hotkey thread panicked"),
                    }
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
                std::io::stdin().read_line(&mut input).unwrap();
                let trimmed_name_model = input.trim().to_string();

                if model_is_existence(&trimmed_name_model) {
                    llm_model = trimmed_name_model;
                    println!("Logger: [{}], Selected: {}", time(), llm_model);
                } else {
                    println!("Failed to select a model");
                }
            }
            "4" => {
                println!("You have selected an automatic selection model. Confirm
your actions as automatic selection can lead to models that
may severely burden your computer [y/n]?");
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).unwrap();
                match input.trim() {
                    "y" | "yes" => {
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

                        if !models.is_empty() && !models[0].is_empty() {
                            llm_model = models[0].to_string();
                        } else {
                            println!("Failed to select a model");
                        }

                        println!("Logger: [{}], Selected: {}", time(), llm_model);
                        continue;
                    }
                    "n" | "no" | "exit" | _ => {
                        break;
                    }
                }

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
             let status = Command::new(COMMAND_LLM)
                .args(["pull", "llama3.2"])
                .status();

            if status.is_ok_and(|status| status.success()) {
                Some("llama3.2".to_string())
            } else {
                None
            }
        }
        "qwen2.5" => {
             let status = Command::new(COMMAND_LLM)
                .args(["pull", "qwen2.5:1.5b"])
                .status();

            if status.is_ok_and(|status| status.success()) {
                Some("qwen2.5:1.5b".to_string())
            } else {
                None
            }
        }
        _ => None,
    }
}

// TODO: больше не использую, но может пригодиться (наверное)
// fn ollama_is_installed() -> bool {
//     let output = Command::new(COMMAND_LLM)
//         .arg("--version")
//         .output()
//         .is_ok_and(|process| process.status.success());
//
//     output
// }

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