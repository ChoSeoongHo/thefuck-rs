//! Port of `thefuck/rules/omnienv_no_such_command.py`.

use crate::prelude::*;

const SUPPORTED_APPS: [&str; 4] = ["goenv", "nodenv", "pyenv", "rbenv"];

fn enabled_by_default() -> bool {
    SUPPORTED_APPS.iter().any(|a| which(a).is_some())
}

fn common_typos(broken: &str) -> &'static [&'static str] {
    match broken {
        "list" => &["versions", "install --list"],
        "remove" => &["uninstall"],
        _ => &[],
    }
}

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &SUPPORTED_APPS, 1, |command| command.output().contains("env: no such command "))
}

fn get_app_commands(app: &str) -> Vec<String> {
    let out = os::run(&os::ProcSpec::new(&[app, "commands"])).unwrap_or_else(|e| os::raise(e));
    out.stdout_lines().iter().map(|line| pystr::strip(line).to_string()).collect()
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r"env: no such command ['`]([^']*)'", command.output());
    let broken = pystr::at(&found, 0);
    let mut matched: Vec<String> =
        common_typos(broken).iter().map(|typo| replace_argument(&command.script, broken, typo)).collect();

    let app = pystr::at(command.script_parts(), 0);
    let app_path = which(app);
    if app_path.is_none() && !crate::utils::cache_disabled() {
        // `cache(None)` fails when the cache resolves its dependencies.
        panic!("TypeError: expected str, bytes or os.PathLike object, not NoneType");
    }
    let app_commands =
        cache(&[&app_path.unwrap_or_default()], &format!("omnienv_no_such_command.get_app_commands:{app}"), || {
            get_app_commands(app)
        });
    matched.extend(replace_command(command, broken, &app_commands));
    matched.into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default, ..RuleDef::new("omnienv_no_such_command", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const COMMANDS: &str = "--version\nactivate\ncommands\ncompletions\ndeactivate\nexec_\nglobal\nhelp\nhooks\ninit\ninstall\nlocal\nprefix_\nrealpath.dylib\nrehash\nroot\nshell\nshims\nuninstall\nversion_\nversion-file\nversion-file-read\nversion-file-write\nversion-name_\nversion-origin\nversions\nvirtualenv\nvirtualenv-delete_\nvirtualenv-init\nvirtualenv-prefix\nvirtualenvs_\nvirtualenvwrapper\nvirtualenvwrapper_lazy\nwhence\nwhich_\n";

    fn setup() {
        mock_run_stdout(COMMANDS);
    }

    fn output(pyenv_cmd: &str) -> String {
        format!("pyenv: no such command `{pyenv_cmd}'")
    }

    #[test]
    fn test_match() {
        setup();
        for (script, pyenv_cmd) in [("pyenv globe", "globe"), ("pyenv intall 3.8.0", "intall"), ("pyenv list", "list")]
        {
            assert!(match_(&cmd(script, &output(pyenv_cmd))), "{script}");
        }
    }

    #[test]
    fn test_match_goenv_output_quote() {
        setup();
        assert!(match_(&cmd("goenv list", "goenv: no such command 'list'")));
    }

    #[test]
    fn test_not_match() {
        setup();
        for (script, out) in [
            ("pyenv global", "system"),
            ("pyenv versions", "  3.7.0\n  3.7.1\n* 3.7.2\n"),
            ("pyenv install --list", "  3.7.0\n  3.7.1\n  3.7.2\n"),
        ] {
            assert!(!match_(&cmd(script, out)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, pyenv_cmd, result) in [
            ("pyenv globe", "globe", "pyenv global"),
            ("pyenv intall 3.8.0", "intall", "pyenv install 3.8.0"),
            ("pyenv list", "list", "pyenv install --list"),
            ("pyenv remove 3.8.0", "remove", "pyenv uninstall 3.8.0"),
        ] {
            setup();
            let new = get_new_command(&cmd(script, &output(pyenv_cmd))).into_vec();
            assert!(new.iter().any(|c| c == result), "{script}: {new:?}");
        }
    }

    #[test]
    fn enabled_when_any_app_available() {
        mock_which(|name| (name == "rbenv").then(|| "/usr/bin/rbenv".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }

    #[test]
    fn missing_app_fails_like_cache_of_none() {
        mock_which(|_| None);
        crate::utils::set_cache_disabled(false);
        let err = crate::exc::catch(|| get_new_command(&cmd("pyenv globe", &output("globe")))).unwrap_err();
        assert_eq!(err.message, "TypeError: expected str, bytes or os.PathLike object, not NoneType");
    }
}
