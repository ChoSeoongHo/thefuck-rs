//! Port of `thefuck/rules/sudo.py`.

use crate::prelude::*;

const PATTERNS: [&str; 28] = [
    "permission denied",
    "eacces",
    "pkg: insufficient privileges",
    "you cannot perform this operation unless you are root",
    "non-root users cannot",
    "operation not permitted",
    "not super-user",
    "superuser privilege",
    "root privilege",
    "this command has to be run under the root user.",
    "this operation requires root.",
    "requested operation requires superuser privilege",
    "must be run as root",
    "must run as root",
    "must be superuser",
    "must be root",
    "need to be root",
    "need root",
    "needs to be run as root",
    "only root can ",
    "you don't have access to the history db.",
    "authentication is required",
    "edspermissionerror",
    "you don't have write permissions",
    "use `sudo`",
    "sudorequirederror",
    "error: insufficient privileges",
    "updatedb: can not open a temporary file",
];

fn match_(command: &Command) -> bool {
    let parts = command.script_parts();
    if !parts.is_empty() && !parts.iter().any(|p| p == "&&") && parts[0] == "sudo" {
        return false;
    }

    let output = command.output().to_lowercase();
    PATTERNS.iter().any(|pattern| output.contains(pattern))
}

fn get_new_command(command: &Command) -> NewCommand {
    if command.script.contains("&&") {
        let parts: Vec<&str> =
            command.script_parts().iter().map(String::as_str).filter(|part| *part != "sudo").collect();
        format!("sudo sh -c \"{}\"", parts.join(" ")).into()
    } else if command.script.contains('>') {
        format!("sudo sh -c \"{}\"", command.script.replace('"', "\\\"")).into()
    } else {
        format!("sudo {}", command.script).into()
    }
}

pub const RULE: RuleDef = RuleDef::new("sudo", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for output in [
            "Permission denied",
            "permission denied",
            "npm ERR! Error: EACCES, unlink",
            "requested operation requires superuser privilege",
            "need to be root",
            "need root",
            "shutdown: NOT super-user",
            "Error: This command has to be run with superuser privileges (under the root user on most systems).",
            "updatedb: can not open a temporary file for `/var/lib/mlocate/mlocate.db",
            "must be root",
            "You don't have access to the history DB.",
            "error: [Errno 13] Permission denied: '/usr/local/lib/python2.7/dist-packages/ipaddr.py'",
        ] {
            assert!(match_(&cmd("", output)), "{output}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("", "")));
        assert!(!match_(&cmd("sudo ls", "Permission denied")));
    }

    #[test]
    fn test_get_new_command() {
        for (before, after) in [
            ("ls", "sudo ls"),
            ("echo a > b", "sudo sh -c \"echo a > b\""),
            ("echo \"a\" >> b", "sudo sh -c \"echo \\\"a\\\" >> b\""),
            ("mkdir && touch a", "sudo sh -c \"mkdir && touch a\""),
        ] {
            assert_eq!(get_new_command(&cmd(before, "")), after, "{before}");
        }
    }
}
