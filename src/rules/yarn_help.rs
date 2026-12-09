//! Port of `thefuck/rules/yarn_help.py`.

use crate::prelude::*;
use crate::system::open_command;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["yarn"], 2, |command| {
        command.script_parts()[1] == "help" && command.output().contains("for documentation about this command.")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r"Visit ([^ ]*) for documentation about this command.", command.output());
    let url = pystr::at(&found, 0);

    open_command(url).into()
}

pub const RULE: RuleDef = RuleDef::new("yarn_help", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT_CLEAN: &str = "

  Usage: yarn [command] [flags]

  Options:

    -h, --help                      output usage information
    -V, --version                   output the version number
    --verbose                       output verbose messages on internal operations
    --offline                       trigger an error if any required dependencies are not available in local cache
    --prefer-offline                use network only if dependencies are not available in local cache
    --strict-semver                 
    --json                          
    --ignore-scripts                don't run lifecycle scripts
    --har                           save HAR output of network traffic
    --ignore-platform               ignore platform checks
    --ignore-engines                ignore engines check
    --ignore-optional               ignore optional dependencies
    --force                         ignore all caches
    --no-bin-links                  don't generate bin links when setting up packages
    --flat                          only allow one version of a package
    --prod, --production [prod]     
    --no-lockfile                   don't read or generate a lockfile
    --pure-lockfile                 don't generate a lockfile
    --frozen-lockfile               don't generate a lockfile and fail if an update is needed
    --link-duplicates               create hardlinks to the repeated modules in node_modules
    --global-folder <path>          
    --modules-folder <path>         rather than installing modules into the node_modules folder relative to the cwd, output them here
    --cache-folder <path>           specify a custom folder to store the yarn cache
    --mutex <type>[:specifier]      use a mutex to ensure only one yarn instance is executing
    --no-emoji                      disable emoji in output
    --proxy <host>                  
    --https-proxy <host>            
    --no-progress                   disable progress bar
    --network-concurrency <number>  maximum number of concurrent network requests

  Visit https://yarnpkg.com/en/docs/cli/clean for documentation about this command.
";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("yarn help clean", OUTPUT_CLEAN)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("yarn help clean", OUTPUT_CLEAN)),
            open_command("https://yarnpkg.com/en/docs/cli/clean")
        );
    }
}
