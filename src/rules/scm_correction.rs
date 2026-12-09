//! Port of `thefuck/rules/scm_correction.py`.

use crate::prelude::*;

const PATH_TO_SCM: [(&str, &str); 2] = [(".git", "git"), (".hg", "hg")];

fn wrong_scm_pattern(scm: &str) -> &'static str {
    match scm {
        "git" => "fatal: Not a git repository",
        "hg" => "abort: no repository found",
        _ => panic!("KeyError: '{scm}'"),
    }
}

fn get_actual_scm() -> Option<String> {
    memoize("scm_correction._get_actual_scm", "", || {
        PATH_TO_SCM.iter().find(|(path, _)| os::is_dir(path)).map(|(_, scm)| scm.to_string())
    })
}

fn match_(command: &Command) -> bool {
    for_app(command, &["git", "hg"], |command| {
        let scm = pystr::at(command.script_parts(), 0);
        let pattern = wrong_scm_pattern(scm);
        command.output().contains(pattern) && get_actual_scm().is_some()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let scm =
        get_actual_scm().unwrap_or_else(|| panic!("TypeError: sequence item 0: expected str instance, NoneType found"));
    let mut parts = vec![scm];
    parts.extend(pystr::tail(command.script_parts(), 1).iter().cloned());
    parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("scm_correction", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn mock_actual_scm(actual_scm: Option<&'static str>) {
        crate::utils::set_memoize_disabled(true);
        mock_is_dir(move |path| actual_scm.is_some_and(|scm| path == if scm == "git" { ".git" } else { ".hg" }));
    }

    const GIT_ERROR: &str = "fatal: Not a git repository (or any of the parent directories): .git";
    const HG_ERROR: &str = "abort: no repository found in '/home/nvbn/exp/thefuck' (.hg not found)!";

    #[test]
    fn test_match() {
        for (script, output, actual_scm) in [("git log", GIT_ERROR, "hg"), ("hg log", HG_ERROR, "git")] {
            mock_actual_scm(Some(actual_scm));
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output, actual_scm) in [
            ("git log", "", Some("hg")),
            ("git log", GIT_ERROR, None),
            ("hg log", HG_ERROR, None),
            ("not-scm log", HG_ERROR, Some("git")),
        ] {
            mock_actual_scm(actual_scm);
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, actual_scm, result) in [("git log", "hg", "hg log"), ("hg log", "git", "git log")] {
            mock_actual_scm(Some(actual_scm));
            assert_eq!(get_new_command(&cmd(script, "")), result, "{script}");
        }
    }
}
