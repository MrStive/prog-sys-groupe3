mod builtins;
mod executor;
mod history;
mod job;
mod lexer;
mod parser;
mod signal;

use executor::Executor;
use history::History;
use lexer::Lexer;
use parser::Parser;
use std::io::{self, Write};

fn main() {
    let mut executor = Executor::new();
    let mut history = History::new();
    let mut line_number = 1;

    println!("RustShell v0.1.0 - Type 'exit' to quit");
    println!("===================================\n");

    loop {
        // Afficher le prompt
        print!("rustshell:{} $ ", line_number);
        io::stdout().flush().unwrap();

        // Lire la ligne
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                // EOF
                println!("\nexit");
                break;
            }
            Ok(_) => {
                let input = input.trim();

                if input.is_empty() {
                    continue;
                }

                // Ajouter à l'historique
                history.add(input.to_string());

                // Parser
                let mut lexer = Lexer::new(input);
                let tokens = lexer.tokenize();

                let mut parser = Parser::new(tokens);

                match parser.parse() {
                    Ok(pipelines) => {
                        for pipeline in pipelines {
                            let _exit_code = executor.execute_pipeline(&pipeline);
                        }
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }

                line_number += 1;
            }
            Err(e) => {
                eprintln!("Error reading input: {}", e);
            }
        }
    }
}
