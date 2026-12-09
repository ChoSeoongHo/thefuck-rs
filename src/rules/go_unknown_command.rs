//! Port of `thefuck/rules/go_unknown_command.py`.

use crate::prelude::*;

fn golang_commands_uncached() -> Vec<String> {
    let spec = os::ProcSpec::new(&["go"]).stdout(os::Stdio::Inherit).stderr(os::Stdio::Pipe);
    let out = os::run(&spec).unwrap_or_else(|e| os::raise(e));
    out.stderr_lines()
        .iter()
        .map(|line| pystr::strip(line))
        .skip_while(|line| *line != "The commands are:")
        .skip(2)
        .take_while(|line| !line.is_empty())
        .map(|line| line.split(' ').next().expect("split yields at least one item").to_string())
        .collect()
}

fn get_golang_commands() -> Vec<String> {
    match which("go") {
        Some(path) => cache(&[&path], "go_unknown_command.get_golang_commands", golang_commands_uncached),
        None => golang_commands_uncached(),
    }
}

fn match_(command: &Command) -> bool {
    for_app(command, &["go"], |command| command.output().contains("unknown command"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let subcommand = pystr::at(command.script_parts(), 1);
    let closest_subcommand = get_closest(subcommand, &get_golang_commands());
    replace_argument(&command.script, subcommand, &closest_subcommand).into()
}

pub const RULE: RuleDef = RuleDef::new("go_unknown_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use crate::utils::set_memoize_disabled;

    const GO_STDERR: &str = r#"Go is a tool for managing Go source code.

Usage:

	go <command> [arguments]

The commands are:

	bug         start a bug report
	build       compile packages and dependencies
	clean       remove object files and cached files
	doc         show documentation for package or symbol
	env         print Go environment information
	fix         update packages to use new APIs
	fmt         gofmt (reformat) package sources
	generate    generate Go files by processing source
	get         add dependencies to current module and install them
	install     compile and install packages and dependencies
	list        list packages or modules
	mod         module maintenance
	run         compile and run Go program
	test        test packages
	tool        run specified go tool
	version     print Go version
	vet         report likely mistakes in packages

Use "go help <command>" for more information about a command.

Additional help topics:

	buildconstraint build constraints
	buildmode       build modes
	c               calling between Go and C
	cache           build and test caching
	environment     environment variables
	filetype        file types
	go.mod          the go.mod file
	gopath          GOPATH environment variable
	gopath-get      legacy GOPATH go get
	goproxy         module proxy protocol
	importpath      import path syntax
	modules         modules, module versions, and more
	module-get      module-aware go get
	module-auth     module authentication using go.sum
	module-private  module configuration for non-public modules
	packages        package lists and patterns
	testflag        testing flags
	testfunc        testing functions

Use "go help <topic>" for more information about that topic.

"#;
    const BUILD_MISSPELLED_OUTPUT: &str = "go bulid: unknown command\nRun 'go help' for usage.";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("go bulid", BUILD_MISSPELLED_OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("go run", "go run: no go files listed")));
    }

    #[test]
    fn test_get_new_command() {
        set_memoize_disabled(true);
        mock_run(|_| Ok(ProcOutput::with_stderr(GO_STDERR.as_bytes())));
        assert_eq!(get_new_command(&cmd("go bulid", BUILD_MISSPELLED_OUTPUT)), "go build");
    }
}
