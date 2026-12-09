//! Port of `thefuck/rules/sed_unterminated_s.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["sed"], |command| command.output().contains("unterminated `s' command"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut script = crate::shlex::split(&command.script).unwrap_or_else(|e| panic!("ValueError: {e}"));

    for e in script.iter_mut() {
        if (e.starts_with("s/") || e.starts_with("-es/")) && !e.ends_with('/') {
            e.push('/');
        }
    }

    let sh = shell();
    script.iter().map(|part| sh.quote(part)).collect::<Vec<_>>().join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("sed_unterminated_s", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const SED_UNTERMINATED_S: &str = "sed: -e expression #1, char 9: unterminated `s' command";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("sed -e s/foo/bar", SED_UNTERMINATED_S)));
        assert!(match_(&cmd("sed -es/foo/bar", SED_UNTERMINATED_S)));
        assert!(match_(&cmd("sed -e s/foo/bar -e s/baz/quz", SED_UNTERMINATED_S)));
        assert!(!match_(&cmd("sed -e s/foo/bar", "")));
        assert!(!match_(&cmd("sed -es/foo/bar", "")));
        assert!(!match_(&cmd("sed -e s/foo/bar -e s/baz/quz", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("sed -e s/foo/bar", SED_UNTERMINATED_S)), "sed -e s/foo/bar/");
        assert_eq!(get_new_command(&cmd("sed -es/foo/bar", SED_UNTERMINATED_S)), "sed -es/foo/bar/");
        assert_eq!(get_new_command(&cmd(r"sed -e 's/\/foo/bar'", SED_UNTERMINATED_S)), r"sed -e 's/\/foo/bar/'");
        assert_eq!(
            get_new_command(&cmd(r"sed -e s/foo/bar -es/baz/quz", SED_UNTERMINATED_S)),
            r"sed -e s/foo/bar/ -es/baz/quz/"
        );
    }
}
