//! Port of `thefuck/rules/rails_migrations_pending.py`.

use crate::prelude::*;

const SUGGESTION_REGEX: &str = r"To resolve this issue, run:\s+(.*?)\n";

fn match_(command: &Command) -> bool {
    command.output().contains("Migrations are pending. To resolve this issue, run:")
}

fn get_new_command(command: &Command) -> NewCommand {
    let m = pyre::search(SUGGESTION_REGEX, command.output())
        .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"));
    shell().and_(&[m.at(1), &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("rails_migrations_pending", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT_ENV_DEVELOPMENT: &str = "
Migrations are pending. To resolve this issue, run:

        rails db:migrate RAILS_ENV=development
";
    const OUTPUT_ENV_TEST: &str = "
Migrations are pending. To resolve this issue, run:

        bin/rails db:migrate RAILS_ENV=test
";

    #[test]
    fn test_match() {
        for output in [OUTPUT_ENV_DEVELOPMENT, OUTPUT_ENV_TEST] {
            assert!(match_(&cmd("", output)));
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("Environment data not found in the schema. To resolve this issue, run: \n\n", "")));
    }

    #[test]
    fn test_get_new_command() {
        for (script, output, new_command) in [
            ("bin/rspec", OUTPUT_ENV_DEVELOPMENT, "rails db:migrate RAILS_ENV=development && bin/rspec"),
            ("bin/rspec", OUTPUT_ENV_TEST, "bin/rails db:migrate RAILS_ENV=test && bin/rspec"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command);
        }
    }
}
