use std::io::{self, Write};
use std::process::Command;

fn main() {
loop{
    let mut command_name = String::new();
    
    // Print the prompt and immediately flush so it appears before input blocking
    print!("$ ");
    io::stdout().flush().expect("Failed to flush stdout");

    io::stdin()
        .read_line(&mut command_name)
        .expect("Did not enter a correct string");

    if let Some('\n') = command_name.chars().next_back() {
        command_name.pop();
    }
    if let Some('\r') = command_name.chars().next_back() {
        command_name.pop();
    }

    if command_name.is_empty() {
        println!("No command entered.");
        return;
    }

    // Pass the actual program (e.g., "ls") and separate arguments (.arg)
    let _status = Command::new("sh")
        .arg("-c")
        .arg(&command_name)
        .status()
        .expect("Failed to execute command");

}
}
