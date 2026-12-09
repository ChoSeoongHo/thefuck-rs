//! Port of `thefuck/rules/hostscli.py`.

use crate::prelude::*;

const NO_COMMAND: &str = "Error: No such command";
const NO_WEBSITE: &str = "hostscli.errors.WebsiteImportError";

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["hostscli"], |command| {
            [NO_COMMAND, NO_WEBSITE].iter().any(|error| command.output().contains(error))
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        if command.output().contains(NO_WEBSITE) {
            return vec!["hostscli websites"].into();
        }

        let found = pyre::findall(r#"Error: No such command ".*""#, command.output());
        let misspelled_command = pystr::at(&found, 0);
        let commands = ["block", "unblock", "websites", "block_all", "unblock_all"];
        replace_command(command, misspelled_command, &commands).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("hostscli", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn no_website_long() -> String {
        format!(
            "
{NO_WEBSITE}:

No Domain list found for website: a_website_that_does_not_exist

Please raise a Issue here: https://github.com/dhilipsiva/hostscli/issues/new
if you think we should add domains for this website.

type `hostscli websites` to see a list of websites that you can block/unblock
"
        )
    }

    #[test]
    fn test_match() {
        assert!(match_(&cmd("hostscli block a_website_that_does_not_exist", &no_website_long())));
    }

    #[test]
    fn test_get_new_command() {
        let command = cmd("hostscli block a_website_that_does_not_exist", &no_website_long());
        assert_eq!(get_new_command(&command), vec!["hostscli websites"]);
    }

    #[test]
    fn test_get_new_command_no_such_command() {
        // The whole "Error: No such command ..." line is passed as the broken argument, as in the original.
        let command = cmd("hostscli blok", "Error: No such command \"blok\"");
        assert_eq!(get_new_command(&command), vec!["hostscli blok", "hostscli blok", "hostscli blok"]);
    }
}
