use crate::argument_parser::Arguments;
use crate::conf;
use crate::logs;
use crate::output;
use crate::shells::shell;
use crate::utils::which;

pub fn get_alias(known_args: &Arguments) -> String {
    let alias_name = known_args.alias.clone().unwrap_or_default();
    let sh = shell();
    let alias = sh.app_alias(&alias_name);
    if known_args.enable_experimental_instant_mode {
        if which("script").is_none() {
            logs::warn("Instant mode requires `script` app");
        } else {
            return sh.instant_mode_alias(&alias_name);
        }
    }
    alias
}

pub fn print_alias(known_args: &Arguments) {
    conf::init(Some(known_args));
    output::println(&get_alias(known_args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_get_alias() {
        for (instant, script_available, is_instant) in [(true, true, true), (false, true, false), (true, false, false)]
        {
            set_shell_rc(std::rc::Rc::new(crate::shells::Bash));
            set_env("THEFUCK_INSTANT_MODE", "true");
            mock_which(move |name| (name == "script" && script_available).then(|| "/usr/bin/script".to_string()));
            let args = Arguments {
                alias: Some("fuck".into()),
                enable_experimental_instant_mode: instant,
                ..Default::default()
            };
            let alias = get_alias(&args);
            assert_eq!(alias.contains("export PS1="), is_instant, "{instant} {script_available}");
            assert!(alias.contains("function fuck () {"));
        }
    }
}
