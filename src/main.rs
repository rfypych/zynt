//! Zynt CLI
//!
//! Command-line interface for the Zynt language.

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};

use zynt::{run, run_json, Value};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => run_repl(),
        2 => {
            if args[1] == "--help" || args[1] == "-h" {
                print_help();
            } else if args[1] == "--version" || args[1] == "-v" {
                println!("zynt 0.1.0");
            } else {
                run_file(&args[1], false);
            }
        }
        3 => {
            if args[1] == "run" {
                run_file(&args[2], false);
            } else if args[1] == "--json" {
                run_file(&args[2], true);
            } else {
                eprintln!("Unknown command: {}", args[1]);
                print_help();
            }
        }
        _ => {
            eprintln!("Too many arguments");
            print_help();
        }
    }
}

fn print_help() {
    println!(
        r#"Zynt - The AI-Native Programming Language

USAGE:
    zynt [OPTIONS] [FILE]

OPTIONS:
    -h, --help      Print this help message
    -v, --version   Print version information
    --json FILE     Run file and output result as JSON

COMMANDS:
    run FILE        Execute a .zy file
    (no args)       Start interactive REPL

EXAMPLES:
    zynt script.zy          Run a Zynt script
    zynt --json script.zy   Run and output JSON (for AI consumption)
    zynt                    Start REPL
"#
    );
}

fn run_file(path: &str, json_output: bool) {
    match fs::read_to_string(path) {
        Ok(source) => {
            if json_output {
                println!("{}", run_json(&source));
            } else {
                match run(&source) {
                    Ok(value) => {
                        // Only print if the result is not null
                        if !matches!(value, Value::Null) {
                            println!("{}", value);
                        }
                    }
                    Err(err) => {
                        // Use enhanced error display with source context
                        eprintln!("Error: {}", err.format_with_source(&source));
                        std::process::exit(1);
                    }
                }
            }
        }
        Err(err) => {
            eprintln!("Error reading file '{}': {}", path, err);
            std::process::exit(1);
        }
    }
}

fn run_repl() {
    println!("Zynt v0.1.0 - The AI-Native Language");
    println!("Type 'exit' to quit, 'help' for commands.\n");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("zynt> ");
        stdout.flush().ok();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {
                let input = line.trim();
                
                if input.is_empty() {
                    continue;
                }
                
                if input == "exit" || input == "quit" {
                    println!("Goodbye!");
                    break;
                }
                
                if input == "help" {
                    println!("Commands:");
                    println!("  exit, quit  - Exit the REPL");
                    println!("  help        - Show this help");
                    println!("  clear       - Clear screen");
                    println!("\nEnter Zynt code to execute.");
                    continue;
                }
                
                if input == "clear" {
                    print!("\x1B[2J\x1B[1;1H");
                    stdout.flush().ok();
                    continue;
                }

                match run(input) {
                    Ok(value) => {
                        if !matches!(value, Value::Null) {
                            println!("=> {}", value);
                        }
                    }
                    Err(err) => {
                        eprintln!("Error: {}", err);
                    }
                }
            }
            Err(err) => {
                eprintln!("Error reading input: {}", err);
                break;
            }
        }
    }
}
