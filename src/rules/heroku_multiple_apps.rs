//! Port of `thefuck/rules/heroku_multiple_apps.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["heroku"], |command| {
        command.output().contains("https://devcenter.heroku.com/articles/multiple-environments")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let apps = pyre::findall(r"([^ ]*) \([^)]*\)", command.output());
    apps.iter().map(|app| format!("{} --app {}", command.script, app)).collect::<Vec<_>>().into()
}

pub const RULE: RuleDef = RuleDef::new("heroku_multiple_apps", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const SUGGEST_OUTPUT: &str = r#"
 ▸    Multiple apps in git remotes
 ▸    Usage: --remote heroku-dev
 ▸    or: --app myapp-dev
 ▸    Your local git repository has more than 1 app referenced in git remotes.
 ▸    Because of this, we can't determine which app you want to run this command against.
 ▸    Specify the app you want with --app or --remote.
 ▸    Heroku remotes in repo:
 ▸    myapp (heroku)
 ▸    myapp-dev (heroku-dev)
 ▸
 ▸    https://devcenter.heroku.com/articles/multiple-environments
"#;
    const NOT_MATCH_OUTPUT: &str = r#"
=== HEROKU_POSTGRESQL_TEAL_URL, DATABASE_URL
Plan:                  Hobby-basic
Status:                Available
Connections:           20/20
PG Version:            9.6.4
Created:               2017-01-01 00:00 UTC
Data Size:             99.9 MB
Tables:                99
Rows:                  12345/10000000 (In compliance)
Fork/Follow:           Unsupported
Rollback:              Unsupported
Continuous Protection: Off
Add-on:                postgresql-round-12345
"#;
    #[test]
    fn test_match() {
        assert!(match_(&cmd("heroku pg", SUGGEST_OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("heroku pg", NOT_MATCH_OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        let command = cmd("heroku pg", SUGGEST_OUTPUT);
        assert_eq!(get_new_command(&command), vec!["heroku pg --app myapp", "heroku pg --app myapp-dev"]);
    }
}
