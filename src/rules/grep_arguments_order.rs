//! Port of `thefuck/rules/grep_arguments_order.py`.

use crate::prelude::*;

fn get_actual_file(parts: &[String]) -> Option<&String> {
    pystr::tail(parts, 1).iter().find(|part| os::is_file(part) || os::is_dir(part))
}

fn match_(command: &Command) -> bool {
    for_app(command, &["grep", "egrep"], |command| {
        command.output().contains(": No such file or directory")
            && get_actual_file(command.script_parts()).is_some_and(|file| !file.is_empty())
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let actual_file = get_actual_file(command.script_parts());
    let mut parts = command.script_parts().to_vec();
    // Moves file to the end of the script:
    let Some(actual_file) = actual_file else { panic!("ValueError: list.remove(x): x not in list") };
    let index = parts.iter().position(|p| p == actual_file).expect("found among the parts");
    let actual_file = parts.remove(index);
    parts.push(actual_file);
    parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("grep_arguments_order", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(file: &str) -> String {
        format!("grep: {file}: No such file or directory")
    }

    fn setup() {
        mock_is_file(|x| !x.starts_with('-'));
    }

    #[test]
    fn test_match() {
        setup();
        for (script, file) in [
            ("grep test.py test", "test"),
            ("grep -lir . test", "test"),
            ("egrep test.py test", "test"),
            ("egrep -lir . test", "test"),
        ] {
            assert!(match_(&cmd(script, &output(file))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for (script, output) in [
            ("cat test.py", output("test")),
            ("grep test test.py", String::new()),
            ("grep -lir test .", String::new()),
            ("egrep test test.py", String::new()),
            ("egrep -lir test .", String::new()),
        ] {
            assert!(!match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        setup();
        for (script, result) in [
            ("grep test.py test", "grep test test.py"),
            ("grep -lir . test", "grep -lir test ."),
            ("grep . test -lir", "grep test -lir ."),
            ("egrep test.py test", "egrep test test.py"),
            ("egrep -lir . test", "egrep -lir test ."),
            ("egrep . test -lir", "egrep test -lir ."),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output("test"))), result, "{script}");
        }
    }
}
