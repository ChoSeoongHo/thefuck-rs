//! Port of `thefuck/rules/choco_install.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["choco", "cinst"], |command| {
        (command.script.starts_with("choco install") || command.script_parts().iter().any(|p| p == "cinst"))
            && command.output().contains("Installing the following packages")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    // Find the argument that is the package name
    for script_part in command.script_parts() {
        if !["choco", "cinst", "install"].contains(&script_part.as_str())
            // Need exact match (bc chocolatey is a package)
            && !script_part.starts_with('-')
            // Leading hyphens are parameters; some packages contain them though
            && !script_part.contains('=')
            && !script_part.contains('/')
        // These are certainly parameters
        {
            return command.script.replace(script_part.as_str(), &format!("{script_part}.install")).into();
        }
    }
    NewCommand::Many(Vec::new())
}

fn enabled_by_default() -> bool {
    which("choco").is_some() || which("cinst").is_some()
}

pub const RULE: RuleDef = RuleDef { enabled_by_default, ..RuleDef::new("choco_install", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const PACKAGE_NOT_FOUND_ERROR: &str = "Chocolatey v0.10.15
Installing the following packages:
logstitcher
By installing you accept licenses for the packages.
logstitcher not installed. The package was not found with the source(s) listed.
 Source(s): 'https://chocolatey.org/api/v2/'
 NOTE: When you specify explicit sources, it overrides default sources.
If the package version is a prerelease and you didn't specify `--pre`,
 the package may not be found.
Please see https://chocolatey.org/docs/troubleshooting for more
 assistance.

Chocolatey installed 0/1 packages. 1 packages failed.
 See the log for details (C:\\ProgramData\\chocolatey\\logs\\chocolatey.log).

Failures
 - logstitcher - logstitcher not installed. The package was not found with the source(s) listed.
 Source(s): 'https://chocolatey.org/api/v2/'
 NOTE: When you specify explicit sources, it overrides default sources.
If the package version is a prerelease and you didn't specify `--pre`,
 the package may not be found.
Please see https://chocolatey.org/docs/troubleshooting for more
 assistance.
";

    #[test]
    fn test_match() {
        for script in [
            "choco install logstitcher",
            "cinst logstitcher",
            "choco install logstitcher -y",
            "cinst logstitcher -y",
            "choco install logstitcher -y -n=test",
            "cinst logstitcher -y -n=test",
            "choco install logstitcher -y -n=test /env",
            "cinst logstitcher -y -n=test /env",
            "choco install chocolatey -y",
            "cinst chocolatey -y",
        ] {
            assert!(match_(&cmd(script, PACKAGE_NOT_FOUND_ERROR)), "{script}");
        }
    }

    // `not_test_match` in the original is not collected by pytest (it lacks the `test_` prefix);
    // it is ported as a real test anyway.
    #[test]
    fn not_test_match() {
        for script in [
            "choco /?",
            "choco upgrade logstitcher",
            "cup logstitcher",
            "choco upgrade logstitcher -y",
            "cup logstitcher -y",
            "choco upgrade logstitcher -y -n=test",
            "cup logstitcher -y -n=test",
            "choco upgrade logstitcher -y -n=test /env",
            "cup logstitcher -y -n=test /env",
            "choco upgrade chocolatey -y",
            "cup chocolatey -y",
            "choco uninstall logstitcher",
            "cuninst logstitcher",
            "choco uninstall logstitcher -y",
            "cuninst logstitcher -y",
            "choco uninstall logstitcher -y -n=test",
            "cuninst logstitcher -y -n=test",
            "choco uninstall logstitcher -y -n=test /env",
            "cuninst logstitcher -y -n=test /env",
            "choco uninstall chocolatey -y",
            "cuninst chocolatey -y",
        ] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (before, after) in [
            ("choco install logstitcher", "choco install logstitcher.install"),
            ("cinst logstitcher", "cinst logstitcher.install"),
            ("choco install logstitcher -y", "choco install logstitcher.install -y"),
            ("cinst logstitcher -y", "cinst logstitcher.install -y"),
            ("choco install logstitcher -y -n=test", "choco install logstitcher.install -y -n=test"),
            ("cinst logstitcher -y -n=test", "cinst logstitcher.install -y -n=test"),
            ("choco install logstitcher -y -n=test /env", "choco install logstitcher.install -y -n=test /env"),
            ("cinst logstitcher -y -n=test /env", "cinst logstitcher.install -y -n=test /env"),
            ("choco install chocolatey -y", "choco install chocolatey.install -y"),
            ("cinst chocolatey -y", "cinst chocolatey.install -y"),
        ] {
            assert_eq!(get_new_command(&cmd(before, "")), after, "{before}");
        }
    }

    #[test]
    fn no_package_name_gives_empty_list() {
        assert_eq!(get_new_command(&cmd("choco install -y", "")), Vec::<&str>::new());
    }

    #[test]
    fn enabled_when_choco_or_cinst_exists() {
        mock_which(|name| (name == "cinst").then(|| "C:\\cinst.exe".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|name| (name == "choco").then(|| "C:\\choco.exe".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
