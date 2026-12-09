//! Port of `thefuck/rules/yarn_command_not_found.py`.

use crate::prelude::*;

const REGEX: &str = r#"error Command "(.*)" not found."#;

fn match_(command: &Command) -> bool {
    for_app(command, &["yarn"], |command| !pyre::findall(REGEX, command.output()).is_empty())
}

fn npm_command(task: &str) -> Option<&'static str> {
    (task == "require").then_some("add")
}

fn get_all_tasks() -> Vec<String> {
    let compute = || {
        let proc = os::run(&os::ProcSpec::new(&["yarn", "--help"])).unwrap_or_else(|e| os::raise(e));
        let mut should_yield = false;
        let mut tasks = Vec::new();
        for line in proc.stdout_lines() {
            let line = pystr::strip(&line);

            if line.contains("Commands:") {
                should_yield = true;
                continue;
            }

            if should_yield && line.contains("- ") {
                tasks.push(line.split(' ').next_back().unwrap_or("").to_string());
            }
        }
        tasks
    };
    match which("yarn") {
        Some(yarn) => cache(&[&yarn], "yarn_command_not_found._get_all_tasks", compute),
        None => compute(),
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(REGEX, command.output());
    let misspelled_task = pystr::at(&found, 0);
    match npm_command(misspelled_task) {
        Some(yarn_command) => replace_argument(&command.script, misspelled_task, yarn_command).into(),
        None => {
            let tasks = get_all_tasks();
            replace_command(command, misspelled_task, &tasks).into()
        }
    }
}

pub const RULE: RuleDef = RuleDef::new("yarn_command_not_found", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(command: &str) -> String {
        format!("\nerror Command \"{command}\" not found.\n")
    }

    const YARN_HELP_STDOUT: &str = "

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

  Commands:

    - access
    - add
    - bin
    - cache
    - check
    - clean
    - config
    - generate-lock-entry
    - global
    - import
    - info
    - init
    - install
    - licenses
    - link
    - list
    - login
    - logout
    - outdated
    - owner
    - pack
    - publish
    - remove
    - run
    - tag
    - team
    - unlink
    - upgrade
    - upgrade-interactive
    - version
    - versions
    - why

  Run `yarn help COMMAND` for more information on specific commands.
  Visit https://yarnpkg.com/en/docs/cli/ to learn more about Yarn.
";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("yarn whyy webpack", &output("whyy"))));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("npm nuild", &output("nuild"))));
        assert!(!match_(&cmd("yarn install", "")));
    }

    #[test]
    fn test_get_new_command() {
        for (script, out, result) in [
            ("yarn whyy webpack", output("whyy"), "yarn why webpack"),
            ("yarn require lodash", output("require"), "yarn add lodash"),
        ] {
            mock_run_stdout(YARN_HELP_STDOUT);
            assert_eq!(get_new_command(&cmd(script, &out)).into_vec()[0], result, "{script}");
        }
    }
}
