use std::io::{self, Write};

pub fn start_repl() {
    loop {
        let command = get_command();

        match command {
            Command::Exit => break,
            Command::Default => {
                println!("Type 'help' for a list of commands or type 'exit' to close");
            }
        }
    }
}

enum Command {
    Exit,
    Default,
}

fn cleanup_input(input: &str) -> String {
    input.trim().to_ascii_lowercase()
}

fn get_user_input() -> String {
    let mut input = String::new();

    print!("> ");
    io::stdout().flush().unwrap();
    input.clear();
    io::stdin().read_line(&mut input).unwrap();

    cleanup_input(&input)
}

fn get_command() -> Command {
    let input = get_user_input();
    match input.as_str() {
        "exit" => Command::Exit,
        _ => Command::Default,
    }
}
