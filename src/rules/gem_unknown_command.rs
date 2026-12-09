//! Port of `thefuck/rules/gem_unknown_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["gem"], |command| {
        command.output().contains("ERROR:  While executing gem ... (Gem::CommandLineError)")
            && command.output().contains("Unknown command")
    })
}

fn get_unknown_command(command: &Command) -> String {
    let found = pyre::findall(r"Unknown command (.*)$", command.output());
    pystr::at(&found, 0).clone()
}

fn all_commands_uncached() -> Vec<String> {
    let out = os::run(&os::ProcSpec::new(&["gem", "help", "commands"])).unwrap_or_else(|e| os::raise(e));
    out.stdout_lines()
        .iter()
        .filter(|line| line.starts_with("    "))
        .map(|line| pystr::strip(line).split(' ').next().expect("split yields at least one item").to_string())
        .collect()
}

fn get_all_commands() -> Vec<String> {
    match which("gem") {
        Some(path) => cache(&[&path], "gem_unknown_command._get_all_commands", all_commands_uncached),
        None => all_commands_uncached(),
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    let unknown_command = get_unknown_command(command);
    let all_commands = get_all_commands();
    replace_command(command, &unknown_command, &all_commands).into()
}

pub const RULE: RuleDef = RuleDef::new("gem_unknown_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GEM_HELP: &str = r#"
GEM commands are:

    build             Build a gem from a gemspec
    cert              Manage RubyGems certificates and signing settings
    check             Check a gem repository for added or missing files
    cleanup           Clean up old versions of installed gems
    contents          Display the contents of the installed gems
    dependency        Show the dependencies of an installed gem
    environment       Display information about the RubyGems environment
    fetch             Download a gem and place it in the current directory
    generate_index    Generates the index files for a gem server directory
    help              Provide help on the 'gem' command
    install           Install a gem into the local repository
    list              Display local gems whose name matches REGEXP
    lock              Generate a lockdown list of gems
    mirror            Mirror all gem files (requires rubygems-mirror)
    open              Open gem sources in editor
    outdated          Display all gems that need updates
    owner             Manage gem owners of a gem on the push server
    pristine          Restores installed gems to pristine condition from files
                      located in the gem cache
    push              Push a gem up to the gem server
    query             Query gem information in local or remote repositories
    rdoc              Generates RDoc for pre-installed gems
    search            Display remote gems whose name matches REGEXP
    server            Documentation and gem repository HTTP server
    sources           Manage the sources and cache file RubyGems uses to search
                      for gems
    specification     Display gem specification (in yaml)
    stale             List gems along with access times
    uninstall         Uninstall gems from the local repository
    unpack            Unpack an installed gem to the current directory
    update            Update installed gems to the latest version
    which             Find the location of a library file you can require
    yank              Remove a pushed gem from the index

For help on a particular command, use 'gem help COMMAND'.

Commands may be abbreviated, so long as they are unambiguous.
e.g. 'gem i rake' is short for 'gem install rake'.

"#;
    fn output(command: &str) -> String {
        format!("\nERROR:  While executing gem ... (Gem::CommandLineError)\n    Unknown command {command}\n")
    }

    #[test]
    fn test_match() {
        for (script, command) in [("gem isntall jekyll", "isntall"), ("gem last --local", "last")] {
            mock_run_stdout(GEM_HELP);
            assert!(match_(&cmd(script, &output(command))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, out) in [("gem install jekyll", String::new()), ("git log", output("log"))] {
            mock_run_stdout(GEM_HELP);
            assert!(!match_(&cmd(script, &out)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, out, result) in [
            ("gem isntall jekyll", output("isntall"), "gem install jekyll"),
            ("gem last --local", output("last"), "gem list --local"),
        ] {
            mock_run_stdout(GEM_HELP);
            let new_command = get_new_command(&cmd(script, &out)).into_vec();
            assert_eq!(new_command[0], result, "{script}");
        }
    }
}
