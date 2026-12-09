//! Port of `thefuck/rules/cpp11.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["g++", "clang++"], |command| {
        command.output().contains("This file requires compiler and library support for the ISO C++ 2011 standard.")
            || command.output().contains("-Wc++11-extensions")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("{} -std=c++11", command.script).into()
}

pub const RULE: RuleDef = RuleDef::new("cpp11", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GCC_OUTPUT: &str = "In file included from foo.cpp:1:\n/usr/include/c++/4.6/x.h:30:2: error: #error This file requires compiler and library support for the ISO C++ 2011 standard. This support is currently experimental, and must be enabled with the -std=c++11 or -std=gnu++11 compiler options.\n";
    const CLANG_OUTPUT: &str =
        "foo.cpp:3:10: warning: 'auto' type specifier is a C++11 extension [-Wc++11-extensions]\n";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("g++ foo.cpp", GCC_OUTPUT)));
        assert!(match_(&cmd("clang++ foo.cpp", CLANG_OUTPUT)));
        assert!(match_(&cmd("/usr/bin/g++ foo.cpp", GCC_OUTPUT)));
        assert!(match_(&cmd("g++", GCC_OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("g++ foo.cpp", "")));
        assert!(!match_(&cmd("gcc foo.cpp", GCC_OUTPUT)));
        assert!(!match_(&cmd("clang foo.cpp", CLANG_OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("g++ foo.cpp", GCC_OUTPUT)), "g++ foo.cpp -std=c++11");
        assert_eq!(get_new_command(&cmd("clang++ -o foo foo.cpp", CLANG_OUTPUT)), "clang++ -o foo foo.cpp -std=c++11");
    }
}
