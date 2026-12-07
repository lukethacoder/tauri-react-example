use serde::Deserialize;
use std::str;
use std::process::{Command};
use tauri::command;

#[derive(Debug, Deserialize)]
pub struct RequestBody {
  id: i32,
  name: String,
}

#[command]
pub fn hello_world_test(event: String) -> Option<String> {
  let stdout = hello_world(event);
  Some(stdout)
}

#[command]
pub fn ls_test(event: String) -> Option<String> {
  let stdout = ls(event);
  Some(stdout)
}

pub fn hello_world(event: String) -> String {
  event
}

pub fn ls(event: String) -> String {
  let output = Command::new("ls")
    .output()
    .expect("failed to execute process");

    print!("event: {}", event);
  let stdout = String::from_utf8(output.stdout).unwrap();
  return stdout;
}

#[cfg(test)]
mod tests {
  use super::hello_world_test;

  #[test]
  fn greeting_returns_shell_syntax_as_literal_text() {
    for input in [
      "hello & echo should-not-run",
      "$(echo should-not-run); echo ignored",
      "%PATH% | echo ignored",
      "  hello \"Rust\" 🦀\nnext line  ",
      "",
    ] {
      assert_eq!(hello_world_test(input.to_string()), Some(input.to_string()));
    }
  }
}
