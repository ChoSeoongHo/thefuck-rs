//! Port of `thefuck/rules/workon_doesnt_exists.py`.

use crate::prelude::*;

fn get_all_environments() -> Vec<String> {
    memoize("workon_doesnt_exists._get_all_environments", "", || {
        let expanded = os::expanduser("~/.virtualenvs");
        if expanded.starts_with('~') {
            panic!("RuntimeError: Could not determine home directory.");
        }
        let root = crate::conf::path_str(&[&expanded]);
        if !os::is_dir(&root) {
            return Vec::new();
        }

        let children = os::listdir(&root).unwrap_or_else(|e| os::raise_listdir(e, &root));
        children.into_iter().filter(|child| os::is_dir(&crate::conf::path_str(&[&root, child]))).collect()
    })
}

fn match_(command: &Command) -> bool {
    for_app(command, &["workon"], |command| {
        let parts = command.script_parts();
        parts.len() >= 2 && !get_all_environments().contains(&parts[1])
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let misspelled_env = pystr::at(command.script_parts(), 1);
    let create_new = format!("mkvirtualenv {misspelled_env}");

    let available = get_all_environments();
    if !available.is_empty() {
        let mut result = replace_command(command, misspelled_env, &available);
        result.push(create_new);
        result.into()
    } else {
        create_new.into()
    }
}

pub const RULE: RuleDef = RuleDef::new("workon_doesnt_exists", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn set_home() {
        set_env("HOME", "/home/test");
        set_env("USERPROFILE", "/home/test");
    }

    fn envs() {
        set_home();
        let root = crate::conf::path_str(&["/home/test/.virtualenvs"]);
        let dirs =
            [root.clone(), crate::conf::path_str(&[&root, "thefuck"]), crate::conf::path_str(&[&root, "code_view"])];
        mock_is_dir(move |path| dirs.iter().any(|dir| dir == path));
        mock_listdir(move |path| {
            assert_eq!(path, root);
            Ok(vec!["thefuck".to_string(), "code_view".to_string(), "a_file".to_string()])
        });
    }

    #[test]
    fn test_match() {
        envs();
        for script in ["workon tehfuck", "workon code-view", "workon new-env"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        envs();
        for script in ["workon thefuck", "workon code_view", "work on tehfuck"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        envs();
        for (script, result) in [
            ("workon tehfuck", "workon thefuck"),
            ("workon code-view", "workon code_view"),
            ("workon zzzz", "mkvirtualenv zzzz"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")).into_vec()[0], result, "{script}");
        }
    }

    #[test]
    fn no_virtualenvs_directory() {
        set_home();
        mock_is_dir(|_| false);
        assert_eq!(get_new_command(&cmd("workon zzzz", "")), "mkvirtualenv zzzz");
        assert!(match_(&cmd("workon zzzz", "")));
    }
}
