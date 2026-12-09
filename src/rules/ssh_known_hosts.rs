//! Port of `thefuck/rules/ssh_known_hosts.py`.

use crate::prelude::*;

const COMMANDS: [&str; 2] = ["ssh", "scp"];

const PATTERNS: [&str; 3] = [
    r"WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!",
    r"WARNING: POSSIBLE DNS SPOOFING DETECTED!",
    r"Warning: the \S+ host key for '([^']+)' differs from the key for the IP address '([^']+)'",
];

fn match_(command: &Command) -> bool {
    for_app(command, &COMMANDS, |command| {
        if command.script.is_empty() {
            return false;
        }
        if !COMMANDS.iter().any(|c| command.script.starts_with(c)) {
            return false;
        }
        PATTERNS.iter().any(|pattern| pyre::search(pattern, command.output()).is_some())
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    command.script.clone().into()
}

fn side_effect(old_cmd: &Command, _command: &str) {
    let offending = pyre::findall_groups_flags(
        r"(?:Offending (?:key for IP|\S+ key)|Matching host key) in ([^:]+):(\d+)",
        old_cmd.output(),
        pyre::MULTILINE,
    );
    for pair in offending {
        let (filepath, lineno) = (&pair[0], &pair[1]);
        let text = os::read_to_string(filepath).unwrap_or_else(|e| os::raise_for(e, filepath));
        let mut lines = pystr::readlines_universal(&text);
        let index = pystr::parse_int(lineno)
            .and_then(|n| n.checked_sub(1))
            .unwrap_or_else(|| panic!("IndexError: cannot fit 'int' into an index-sized integer"));
        let index = if index < 0 { index + lines.len() as i64 } else { index };
        if index < 0 || index as usize >= lines.len() {
            panic!("IndexError: list assignment index out of range");
        }
        lines.remove(index as usize);
        // Text-mode writes translate newlines on Windows.
        let data = if cfg!(windows) { lines.concat().replace('\n', "\r\n") } else { lines.concat() };
        os::write_string(filepath, &data).unwrap_or_else(|e| os::raise_for(e, filepath));
    }
}

pub const RULE: RuleDef =
    RuleDef { side_effect: Some(side_effect), ..RuleDef::new("ssh_known_hosts", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const KNOWN_HOSTS: &str =
        "123.234.567.890 asdjkasjdakjsd\n98.765.432.321 ejioweojwejrosj\n111.222.333.444 qwepoiwqepoiss\n";

    fn ssh_error(dir: &TempDir) -> (String, String) {
        let path = dir.join("known_hosts");
        os::write_string(&path, KNOWN_HOSTS).unwrap();
        let errormsg = format!(
            "@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
IT IS POSSIBLE THAT SOMEONE IS DOING SOMETHING NASTY!
Someone could be eavesdropping on you right now (man-in-the-middle attack)!
It is also possible that a host key has just been changed.
The fingerprint for the RSA key sent by the remote host is
b6:cb:07:34:c0:a0:94:d3:0d:69:83:31:f4:c5:20:9b.
Please contact your system administrator.
Add correct host key in {path} to get rid of this message.
Offending RSA key in {path}:2
RSA host key for 98.765.432.321 has changed and you have requested strict checking.
Host key verification failed."
        );
        (errormsg, path)
    }

    #[test]
    fn test_match() {
        let dir = TempDir::new();
        let (errormsg, _) = ssh_error(&dir);
        assert!(match_(&cmd("ssh", &errormsg)));
        assert!(match_(&cmd("scp something something", &errormsg)));
        assert!(!match_(&cmd(&errormsg, "")));
        assert!(!match_(&cmd("notssh", &errormsg)));
        assert!(!match_(&cmd("ssh", "")));
    }

    #[test]
    #[cfg_attr(windows, ignore = "skipped on Windows like the original test: `[^:]+` stops at the drive colon")]
    fn test_side_effect() {
        let dir = TempDir::new();
        let (errormsg, path) = ssh_error(&dir);
        side_effect(&cmd("ssh user@host", &errormsg), "");
        assert_eq!(
            pystr::readlines_universal(&os::read_to_string(&path).unwrap()),
            ["123.234.567.890 asdjkasjdakjsd\n", "111.222.333.444 qwepoiwqepoiss\n"]
        );
    }

    #[test]
    fn test_get_new_command() {
        let dir = TempDir::new();
        let (errormsg, _) = ssh_error(&dir);
        assert_eq!(get_new_command(&cmd("ssh user@host", &errormsg)), "ssh user@host");
    }
}
