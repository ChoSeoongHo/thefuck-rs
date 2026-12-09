use crate::pyre;
use crate::shells::shell;
use crate::types::{Command, NewCommand};
use crate::utils::is_app;

/// Value a decorated function returns when the command isn't for git (`False`).
pub trait NotGit {
    fn not_git() -> Self;
}

impl NotGit for bool {
    fn not_git() -> Self {
        false
    }
}

impl NotGit for NewCommand {
    fn not_git() -> Self {
        NewCommand::One("False".to_string())
    }
}

/// `@git_support`: resolves git aliases and supports both `git` and `hub`.
pub fn git_support<R: NotGit>(command: &Command, f: impl FnOnce(&Command) -> R) -> R {
    if !is_app(command, &["git", "hub"], 0) {
        return R::not_git();
    }
    match command.output.as_deref() {
        Some(output) if output.contains("trace: alias expansion:") => {
            let search = pyre::search("trace: alias expansion: ([^ ]*) => ([^\n]*)", output)
                .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"));
            let alias = search.at(1).to_string();
            let sh = shell();
            let expansion =
                sh.split_command(search.at(2)).iter().map(|part| sh.quote(part)).collect::<Vec<_>>().join(" ");
            let new_script = pyre::sub(&format!(r"\b{alias}\b"), &expansion, &command.script);
            f(&command.update_script(new_script))
        }
        _ => f(command),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_git_support() {
        for (called, expected, output) in [
            ("git co", "git checkout", "19:22:36.299340 git.c:282   trace: alias expansion: co => 'checkout'"),
            (
                "git com file",
                "git commit --verbose file",
                "19:23:25.470911 git.c:282   trace: alias expansion: com => 'commit' '--verbose'",
            ),
            (
                "git com -m \"Initial commit\"",
                "git commit -m \"Initial commit\"",
                "19:22:36.299340 git.c:282   trace: alias expansion: com => 'commit'",
            ),
            (
                "git br -d some_branch",
                "git branch -d some_branch",
                "19:22:36.299340 git.c:282   trace: alias expansion: br => 'branch'",
            ),
        ] {
            let result = git_support(&Command::new(called, output), |c| NewCommand::One(c.script.clone()));
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_git_support_match() {
        for (script, is_git) in [
            ("git pull", true),
            ("hub pull", true),
            ("git push --set-upstream origin foo", true),
            ("hub push --set-upstream origin foo", true),
            ("ls", false),
            ("cat git", false),
            ("cat hub", false),
        ] {
            for output in [Some(String::new()), None] {
                assert_eq!(git_support(&Command::with_output(script, output), |_| true), is_git);
            }
        }
    }
}
