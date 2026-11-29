# Quantum

Quantum is a small Linux application designed to quickly correct text using locally running Large Language Models (LLMs).

The main idea behind the project is to make text correction as simple and fast as possible. Instead of copying text into a browser or opening a separate editor, you can use a global keyboard shortcut and let a local AI model handle the correction.

## Features

- Quick text correction: Correct text from almost any application without manually opening a separate editor.
- Global hotkey: Press CTRL + F6 to activate text correction.
- Local LLM support: All text processing is handled by locally running language models through Ollama.
- Automatic Ollama startup: Quantum checks whether the Ollama server is running and starts it automatically if necessary.
- Automatic model selection: The application automatically selects an available model, so you do not have to configure everything manually.
- Model installation through CLI: You can download and install a language model directly from the Quantum command line utility.
- Privacy focused: Your text is processed locally instead of being sent to external AI services.

## Requirements

Quantum currently supports Linux only, and even there, support is still partial. Some features may behave differently depending on your desktop environment and system configuration.

The application relies on local LLMs, which means hardware resources matter.

For better performance and correction quality, a relatively powerful computer with a dedicated GPU and a large amount of VRAM is recommended. Larger models generally require more memory and processing power.

You also need Ollama installed on your system.

## Usage

After launching Quantum, you can use the global keyboard shortcut:

CTRL + F6

The application will capture the selected text, process it using the configured local language model and return the corrected version.

Quantum also provides a CLI utility for managing the application and downloading language models without having to use the terminal separately for Ollama commands.

## CAUTION

Quantum is still an experimental project and is under active development.

Some features may be unstable, incomplete or behave unexpectedly. Compatibility is also limited, especially across different Linux desktop environments and display servers.

This application is not recommended for serious commercial, professional or academic work. Do not rely on it for documents where accuracy and reliability are essential.

Use it at your own risk.

## Feedback and Contributions

Quantum is a personal development project, and I am open to criticism, suggestions and ideas for improvement.

If you find a bug, encounter an issue or have an idea that could make the application better, feel free to open an issue or share your feedback.

All constructive criticism and suggestions are welcome.

## License

See the LICENSE file for license information.
