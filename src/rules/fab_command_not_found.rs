//! Port of `thefuck/rules/fab_command_not_found.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["fab"], |command| command.output().contains("Warning: Command(s) not found:"))
}

// We need different behavior then in get_all_matched_commands.
fn get_between(content: &str, start: &str, end: Option<&str>) -> Vec<String> {
    let mut should_yield = false;
    let mut result = Vec::new();
    for line in content.split('\n') {
        if line.contains(start) {
            should_yield = true;
            continue;
        }

        if let Some(end) = end
            && !end.is_empty()
            && line.contains(end)
        {
            return result;
        }

        if should_yield && !line.is_empty() {
            result.push(pystr::strip(line).split(' ').next().expect("split yields at least one item").to_string());
        }
    }
    result
}

fn get_new_command(command: &Command) -> NewCommand {
    let not_found_commands =
        get_between(command.output(), "Warning: Command(s) not found:", Some("Available commands:"));
    let possible_commands = get_between(command.output(), "Available commands:", None);

    let mut script = command.script.clone();
    for not_found in &not_found_commands {
        let fix = get_closest(not_found, &possible_commands);
        script = script.replace(&format!(" {not_found}"), &format!(" {fix}"));
    }

    script.into()
}

pub const RULE: RuleDef = RuleDef::new("fab_command_not_found", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "
Warning: Command(s) not found:
    extenson
    deloyp

Available commands:

    update_config
    prepare_extension
    Template               A string class for supporting $-substitutions.
    deploy
    glob                   Return a list of paths matching a pathname pattern.
    install_web
    set_version
";

    #[test]
    fn test_match() {
        for script in ["fab extenson", "fab deloyp", "fab extenson deloyp"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [("gulp extenson", OUTPUT), ("fab deloyp", "")] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            ("fab extenson", "fab prepare_extension"),
            ("fab extenson:version=2016", "fab prepare_extension:version=2016"),
            (
                "fab extenson:version=2016 install_web set_version:val=0.5.0",
                "fab prepare_extension:version=2016 install_web set_version:val=0.5.0",
            ),
            (
                "fab extenson:version=2016 deloyp:beta=true -H the.fuck",
                "fab prepare_extension:version=2016 deploy:beta=true -H the.fuck",
            ),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), result, "{script}");
        }
    }
}
