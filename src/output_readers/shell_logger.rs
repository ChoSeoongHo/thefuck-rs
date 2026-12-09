//! Reads the command output from an external shell logger (`shell_logger.py`).

use crate::consts::{SHELL_LOGGER_LIMIT, SHELL_LOGGER_SOCKET_ENV};
use crate::logs;
use crate::os;

fn get_socket_path() -> Option<String> {
    os::environ_get(SHELL_LOGGER_SOCKET_ENV)
}

/// Returns `true` if the shell logger socket is available.
pub fn is_available() -> bool {
    match get_socket_path() {
        Some(path) if !path.is_empty() => os::exists(&path),
        _ => false,
    }
}

#[cfg(unix)]
fn get_last_n(n: usize) -> Vec<(String, String)> {
    use std::io::{BufRead, BufReader, Write};
    let path = get_socket_path().expect("checked by is_available");
    let mut client = std::os::unix::net::UnixStream::connect(&path).unwrap_or_else(|e| panic!("OSError: {e}"));
    let request = format!("{}\n", serde_json::json!({"type": "list", "count": n}));
    client.write_all(request.as_bytes()).unwrap_or_else(|e| panic!("OSError: {e}"));
    let mut response = String::new();
    BufReader::new(&client).read_line(&mut response).unwrap_or_else(|e| panic!("OSError: {e}"));
    let value: serde_json::Value =
        serde_json::from_str(&response).unwrap_or_else(|e| panic!("json.decoder.JSONDecodeError: {e}"));
    let commands = value.get("commands").and_then(|c| c.as_array()).unwrap_or_else(|| panic!("KeyError: 'commands'"));
    commands
        .iter()
        .map(|c| {
            let field = |name: &str| {
                c.get(name).and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| panic!("KeyError: '{name}'"))
            };
            (field("command"), field("output"))
        })
        .collect()
}

#[cfg(not(unix))]
fn get_last_n(_n: usize) -> Vec<(String, String)> {
    panic!("AttributeError: module 'socket' has no attribute 'AF_UNIX'")
}

fn get_output_lines(output: &str) -> Vec<String> {
    let lines: Vec<&str> = output.split('\n').collect();
    crate::screen::display(crate::system::get_terminal_columns(), lines.len(), &lines.join("\n"))
}

/// Gets the command output from the shell logger.
pub fn get_output(script: &str) -> Option<String> {
    let _timer = logs::debug_time("Read output from external shell logger");
    let commands = get_last_n(SHELL_LOGGER_LIMIT);
    // The original returns after looking at the first entry only.
    let (command, output) = commands.into_iter().next()?;
    if command == script {
        Some(crate::pystr::strip(&get_output_lines(&output).join("\n")).to_string())
    } else {
        logs::warn("Output isn't available in shell logger");
        None
    }
}
