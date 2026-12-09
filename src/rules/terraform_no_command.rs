//! Port of `thefuck/rules/terraform_no_command.py`.

use crate::prelude::*;

const MISTAKE: &str = r#"(?<=Terraform has no command named ")([^"]+)(?="\.)"#;
const FIX: &str = r#"(?<=Did you mean ")([^"]+)(?="\?)"#;

fn match_(command: &Command) -> bool {
    for_app(command, &["terraform"], |command| {
        pyre::search(MISTAKE, command.output()).is_some() && pyre::search(FIX, command.output()).is_some()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let group0 = |pattern: &str| {
        pyre::search(pattern, command.output())
            .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"))
            .at(0)
            .to_string()
    };
    let mistake = group0(MISTAKE);
    let fix = group0(FIX);
    command.script.replace(&mistake, &fix).into()
}

pub const RULE: RuleDef = RuleDef::new("terraform_no_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [
            ("terraform appyl", "Terraform has no command named \"appyl\". Did you mean \"apply\"?"),
            ("terraform destory", "Terraform has no command named \"destory\". Did you mean \"destroy\"?"),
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
        for (script, output, new_command) in [
            ("terraform appyl", "Terraform has no command named \"appyl\". Did you mean \"apply\"?", "terraform apply"),
            (
                "terraform destory --some-other-option",
                "Terraform has no command named \"destory\". Did you mean \"destroy\"?",
                "terraform destroy --some-other-option",
            ),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command, "{script}");
        }
    }
}
