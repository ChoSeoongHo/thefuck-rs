//! Port of `thefuck/rules/python_module_error.py`.

use crate::prelude::*;

const MISSING_MODULE: &str = r"ModuleNotFoundError: No module named '([^']+)'";

fn match_(command: &Command) -> bool {
    command.output().contains("ModuleNotFoundError: No module named '")
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(MISSING_MODULE, command.output());
    let missing_module = pystr::at(&found, 0);
    shell().and_(&[&format!("pip install {missing_module}"), &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("python_module_error", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn module_error_output(filename: &str, module_name: &str) -> String {
        format!(
            "Traceback (most recent call last):\n  File \"{filename}\", line 1, in <module>\n    import {module_name}\nModuleNotFoundError: No module named '{module_name}'"
        )
    }

    const POSITIVE_TESTS: [(&str, &str, &str, &str); 2] = [
        (
            "python some_script.py",
            "some_script.py",
            "more_itertools",
            "pip install more_itertools && python some_script.py",
        ),
        (
            "./some_other_script.py",
            "some_other_script.py",
            "a_module",
            "pip install a_module && ./some_other_script.py",
        ),
    ];

    #[test]
    fn test_not_match() {
        for command in [
            cmd("python hello_world.py", "Hello World"),
            cmd(
                "./hello_world.py",
                "Traceback (most recent call last):\n  File \"hello_world.py\", line 1, in <module>\n    pritn(\"Hello World\")\nNameError: name 'pritn' is not defined",
            ),
        ] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_match() {
        for (script, filename, module_name, _) in POSITIVE_TESTS {
            assert!(match_(&cmd(script, &module_error_output(filename, module_name))), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, filename, module_name, corrected_script) in POSITIVE_TESTS {
            assert_eq!(
                get_new_command(&cmd(script, &module_error_output(filename, module_name))),
                corrected_script,
                "{script}"
            );
        }
    }
}
