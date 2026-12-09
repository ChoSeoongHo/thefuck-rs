//! Reads the command output from the instant-mode log (`read_log.py`).

use crate::consts::{LOG_SIZE_IN_BYTES, USER_COMMAND_MARK};
use crate::logs;
use crate::os;
use crate::pyre;
use crate::pystr;

/// Splits log lines into `(script_line, lines)` groups, one per prompt.
fn group_by_calls(log: &[String]) -> Vec<(String, Vec<String>)> {
    let ps1 = os::environ_get("PS1").unwrap_or_else(|| panic!("KeyError: 'PS1'"));
    let ps1_newlines = (ps1.matches("\\n").count() + ps1.matches('\n').count()) as i64;
    let mut ps1_counter: i64 = 0;
    let mut script_line: Option<String> = None;
    let mut lines: Vec<String> = Vec::new();
    let mut groups = Vec::new();
    for line in log {
        if line.contains(USER_COMMAND_MARK) || ps1_counter > 0 {
            if let Some(script) = script_line.as_ref().filter(|s| !s.is_empty())
                && ps1_counter == 0
            {
                groups.push((script.clone(), std::mem::take(&mut lines)));
            }
            if ps1_newlines > 0 {
                if ps1_counter <= 0 {
                    ps1_counter = ps1_newlines;
                } else {
                    ps1_counter -= 1;
                }
            }
            script_line = Some(line.clone());
            lines = vec![line.clone()];
        } else if script_line.is_some() {
            lines.push(line.clone());
        }
    }
    if let Some(script) = script_line.filter(|s| !s.is_empty()) {
        groups.push((script, lines));
    }
    groups
}

/// `None` stands for `ScriptNotInLog`.
fn get_script_group_lines(grouped: &[(String, Vec<String>)], script: &str) -> Option<Vec<String>> {
    let parts = crate::shlex::split(script).unwrap_or_else(|e| panic!("ValueError: {e}"));
    grouped
        .iter()
        .rev()
        .find(|(script_line, _)| parts.iter().all(|part| script_line.contains(part.as_str())))
        .map(|(_, lines)| lines.clone())
}

fn get_output_lines(script: &str, data: &[u8]) -> Option<Vec<String>> {
    let data = pystr::decode_utf8(data);
    let data = pyre::sub("\u{0}+$", "", &data);
    let lines: Vec<String> = data.split('\n').map(str::to_string).collect();
    let grouped = group_by_calls(&lines);
    let script_lines = get_script_group_lines(&grouped, script)?;
    let columns = crate::system::get_terminal_columns();
    Some(crate::screen::display(columns, script_lines.len(), &script_lines.join("\n")))
}

enum ReadError {
    Os,
    ScriptNotInLog,
}

/// `mmap.mmap(fd, LOG_SIZE_IN_BYTES, ...)` followed by `_skip_old_lines`.
fn read_log(path: &str) -> Result<Vec<u8>, ReadError> {
    if cfg!(windows) {
        panic!("AttributeError: module 'mmap' has no attribute 'MAP_SHARED'");
    }
    let data = os::read_bytes(path).map_err(|_| ReadError::Os)?;
    if data.len() < LOG_SIZE_IN_BYTES {
        panic!("ValueError: mmap length is greater than file size");
    }
    let size = data.len();
    let start = size.saturating_sub(LOG_SIZE_IN_BYTES);
    if start > LOG_SIZE_IN_BYTES {
        panic!("ValueError: seek out of range");
    }
    Ok(data[start..LOG_SIZE_IN_BYTES].to_vec())
}

/// Reads the script output from the log; `None` when it isn't available.
pub fn get_output(script: &str) -> Option<String> {
    let Some(log_path) = os::environ_get("THEFUCK_OUTPUT_LOG") else {
        logs::warn("Output log isn't specified");
        return None;
    };
    if !os::environ_get("PS1").unwrap_or_default().contains(USER_COMMAND_MARK) {
        logs::warn(
            "PS1 doesn't contain user command mark, please ensure that PS1 is not changed after The Fuck alias initialization",
        );
        return None;
    }
    let result = {
        let _timer = logs::debug_time("Read output from log");
        read_log(&log_path).and_then(|data| get_output_lines(script, &data).ok_or(ReadError::ScriptNotInLog)).map(
            |lines| {
                let output = crate::pystr::strip(&lines.join("\n")).to_string();
                logs::debug(&format!("Received output: {output}"));
                output
            },
        )
    };
    match result {
        Ok(output) => Some(output),
        Err(ReadError::Os) => {
            logs::warn("Can't read output log");
            None
        }
        Err(ReadError::ScriptNotInLog) => {
            logs::warn("Script not found in output log");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn groups_lines_by_prompt() {
        set_env("PS1", &format!("{USER_COMMAND_MARK}$ "));
        let log: Vec<String> = [
            "garbage".to_string(),
            format!("{USER_COMMAND_MARK}$ git brnch"),
            "git: 'brnch' is not a git command.".to_string(),
            format!("{USER_COMMAND_MARK}$ fuck"),
        ]
        .into_iter()
        .collect();
        let grouped = group_by_calls(&log);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].1, vec![log[1].clone(), log[2].clone()]);
        assert_eq!(get_script_group_lines(&grouped, "git brnch"), Some(vec![log[1].clone(), log[2].clone()]));
        assert_eq!(get_script_group_lines(&grouped, "ls"), None);
    }

    #[test]
    fn warns_without_log() {
        no_colors();
        capture();
        assert_eq!(get_output("ls"), None);
        assert_eq!(capture().1, "[WARN] Output log isn't specified\n");
        set_env("THEFUCK_OUTPUT_LOG", "/nonexistent");
        set_env("PS1", "$ ");
        assert_eq!(get_output("ls"), None);
        assert!(capture().1.starts_with("[WARN] PS1 doesn't contain user command mark"));
    }

    #[cfg(unix)]
    #[test]
    fn reads_output_from_log() {
        no_colors();
        let dir = TempDir::new();
        let path = dir.join("log");
        let mut data =
            format!("{USER_COMMAND_MARK}$ git brnch\ngit: 'brnch' is not a git command.\n{USER_COMMAND_MARK}$ fuck\n")
                .into_bytes();
        data.resize(LOG_SIZE_IN_BYTES, 0);
        std::fs::write(&path, data).unwrap();
        set_env("THEFUCK_OUTPUT_LOG", &path);
        set_env("PS1", &format!("{USER_COMMAND_MARK}$ "));
        set_env("COLUMNS", "80");
        // Reference value from pyte 0.8.2 at 80 columns.
        assert_eq!(get_output("git brnch").unwrap(), "git: 'brnch' is not a git command.");
        set_env("THEFUCK_OUTPUT_LOG", &dir.join("missing"));
        capture();
        assert_eq!(get_output("git brnch"), None);
        assert_eq!(capture().1, "[WARN] Can't read output log\n");
    }
}
