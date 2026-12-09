//! Port of `thefuck/rules/gulp_not_task.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["gulp"], |command| command.output().contains("is not in your gulpfile"))
}

fn get_gulp_tasks() -> Vec<String> {
    cache(&["gulpfile.js"], "gulp_not_task.get_gulp_tasks", || {
        let out = os::run(&os::ProcSpec::new(&["gulp", "--tasks-simple"])).unwrap_or_else(|e| os::raise(e));
        out.stdout_lines().iter().map(|line| pystr::slice(line, None, Some(-1))).collect()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r"Task '(\w+)' is not in your gulpfile", command.output());
    let wrong_task = pystr::at(&found, 0);
    replace_command(command, wrong_task, &get_gulp_tasks()).into()
}

pub const RULE: RuleDef = RuleDef::new("gulp_not_task", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(task: &str) -> String {
        format!(
            "[00:41:11] Using gulpfile gulpfile.js\n[00:41:11] Task '{task}' is not in your gulpfile\n[00:41:11] Please check the documentation for proper gulpfile formatting\n"
        )
    }

    #[test]
    fn test_match() {
        assert!(match_(&cmd("gulp srve", &output("srve"))));
    }

    #[test]
    fn test_not_march() {
        for (script, stdout) in [("gulp serve", String::new()), ("cat srve", output("srve"))] {
            assert!(!match_(&cmd(script, &stdout)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        mock_run_stdout("serve \nbuild \ndefault \n");
        let command = cmd("gulp srve", &output("srve"));
        assert_eq!(get_new_command(&command), vec!["gulp serve", "gulp default"]);
    }
}
