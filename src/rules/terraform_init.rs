//! Port of `thefuck/rules/terraform_init.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["terraform"], |command| {
        command.output().to_lowercase().contains("this module is not yet installed")
            || command.output().to_lowercase().contains("initialization required")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    shell().and_(&["terraform init", &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("terraform_init", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [
            ("terraform plan", "Error: Initialization required. Please see the error message above."),
            (
                "terraform plan",
                "This module is not yet installed. Run \"terraform init\" to install all modules required by this configuration.",
            ),
            ("terraform apply", "Error: Initialization required. Please see the error message above."),
            (
                "terraform apply",
                "This module is not yet installed. Run \"terraform init\" to install all modules required by this configuration.",
            ),
        ] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("terraform --version", "Terraform v0.12.2"),
            ("terraform plan", "No changes. Infrastructure is up-to-date."),
            ("terraform apply", "Apply complete! Resources: 0 added, 0 changed, 0 destroyed."),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("terraform plan", "terraform init && terraform plan"),
            ("terraform apply", "terraform init && terraform apply"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command);
        }
    }
}
