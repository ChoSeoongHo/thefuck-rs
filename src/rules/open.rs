//! Port of `thefuck/rules/open.py`.

use crate::prelude::*;

fn is_arg_url(command: &Command) -> bool {
    [".com", ".edu", ".info", ".io", ".ly", ".me", ".net", ".org", ".se", "www."]
        .iter()
        .any(|needle| command.script.contains(needle))
}

fn match_(command: &Command) -> bool {
    for_app(command, &["open", "xdg-open", "gnome-open", "kde-open"], |command| {
        let output = pystr::strip(command.output());
        is_arg_url(command) || (output.starts_with("The file ") && output.ends_with(" does not exist."))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let output = pystr::strip(command.output());
    let mut result = Vec::new();
    if is_arg_url(command) {
        result.push(command.script.replace("open ", "open http://"));
    } else if output.starts_with("The file ") && output.ends_with(" does not exist.") {
        let split = pystr::split_n(&command.script, " ", 1);
        let arg = pystr::at(&split, 1);
        for option in ["touch", "mkdir"] {
            result.push(shell().and_(&[&format!("{option} {arg}"), &command.script]));
        }
    }
    result.into()
}

pub const RULE: RuleDef = RuleDef::new("open", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(script: &str) -> String {
        format!("The file {} does not exist.\n", script.split_once(' ').expect("space").1)
    }

    #[test]
    fn test_is_arg_url() {
        for script in [
            "open foo.com",
            "open foo.edu",
            "open foo.info",
            "open foo.io",
            "open foo.ly",
            "open foo.me",
            "open foo.net",
            "open foo.org",
            "open foo.se",
            "open www.foo.ru",
        ] {
            assert!(is_arg_url(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_is_arg_url() {
        for script in ["open foo", "open bar.txt", "open egg.doc"] {
            assert!(!is_arg_url(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_match() {
        for script in ["open foo.com", "xdg-open foo.com", "gnome-open foo.com", "kde-open foo.com", "open nonest"] {
            assert!(match_(&cmd(script, &output(script))), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("open foo.io", vec!["open http://foo.io"]),
            ("xdg-open foo.io", vec!["xdg-open http://foo.io"]),
            ("gnome-open foo.io", vec!["gnome-open http://foo.io"]),
            ("kde-open foo.io", vec!["kde-open http://foo.io"]),
            ("open nonest", vec!["touch nonest && open nonest", "mkdir nonest && open nonest"]),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(script))), NewCommand::from(new_command), "{script}");
        }
    }
}
