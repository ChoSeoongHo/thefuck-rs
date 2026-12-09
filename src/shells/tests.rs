use super::*;
use crate::testing::*;
use std::rc::Rc;

fn write_history(lines: &str) -> (TempDir, String) {
    let dir = TempDir::new();
    let path = dir.join("history");
    std::fs::write(&path, lines).unwrap();
    (dir, path)
}

fn set_home(dir: &TempDir) {
    set_env("HOME", &dir.path());
    set_env("USERPROFILE", &dir.path());
}

fn no_memoize() {
    crate::utils::set_memoize_disabled(true);
}

mod generic {
    use super::*;

    #[test]
    fn basics() {
        let sh = Generic;
        assert_eq!(sh.from_shell("pwd"), "pwd");
        assert_eq!(sh.to_shell("pwd"), "pwd");
        assert_eq!(sh.and_(&["ls", "cd"]), "ls && cd");
        assert_eq!(sh.or_(&["ls", "cd"]), "ls || cd");
        assert!(sh.get_aliases().is_empty());
        assert!(sh.how_to_configure().is_none());
        assert_eq!(sh.split_command("ls"), vec!["ls"]);
        assert_eq!(sh.split_command("echo café"), vec!["echo", "café"]);
    }

    #[test]
    fn app_alias() {
        let sh = Generic;
        assert!(sh.app_alias("fuck").contains("alias fuck"));
        assert!(sh.app_alias("FUCK").contains("alias FUCK"));
        assert!(sh.app_alias("fuck").contains("thefuck"));
        assert!(sh.app_alias("fuck").contains("TF_ALIAS=fuck PYTHONIOENCODING"));
        assert!(sh.app_alias("fuck").contains("PYTHONIOENCODING=utf-8 thefuck"));
    }

    #[test]
    fn history_is_ignored() {
        let (_dir, path) = write_history("ls\nrm\n");
        set_env("HISTFILE", &path);
        assert!(Generic.get_history().is_empty());
    }

    #[test]
    fn split_command_keeps_escaped_spaces_and_falls_back() {
        assert_eq!(Generic.split_command(r"ls a\ b"), vec!["ls", r"a\ b"]);
        assert_eq!(Generic.split_command("git commit -m \"unclosed"), vec!["git", "commit", "-m", "\"unclosed"]);
    }

    #[test]
    fn info() {
        assert_eq!(Generic.info(), "Generic Shell");
    }

    #[test]
    fn instant_mode_alias_warns() {
        no_colors();
        capture();
        assert_eq!(Generic.instant_mode_alias("fuck"), Generic.app_alias("fuck"));
        assert_eq!(capture().1, "[WARN] Instant mode not supported by your shell\n");
    }
}

mod bash {
    use super::*;

    fn setup() {
        no_memoize();
        set_env(
            "TF_SHELL_ALIASES",
            "alias fuck='eval $(thefuck $(fc -ln -1))'\nalias l='ls -CF'\nalias la='ls -A'\nalias ll='ls -alF'",
        );
    }

    #[test]
    fn from_shell() {
        setup();
        for (before, after) in
            [("pwd", "pwd"), ("fuck", "eval $(thefuck $(fc -ln -1))"), ("awk", "awk"), ("ll", "ls -alF")]
        {
            assert_eq!(Bash.from_shell(before), after);
        }
    }

    #[test]
    fn basics() {
        setup();
        assert_eq!(Bash.to_shell("pwd"), "pwd");
        assert_eq!(Bash.and_(&["ls", "cd"]), "ls && cd");
        assert_eq!(Bash.or_(&["ls", "cd"]), "ls || cd");
        assert_eq!(Bash.split_command("git log -p"), vec!["git", "log", "-p"]);
        assert_eq!(
            Bash.get_aliases(),
            vec![
                ("fuck".to_string(), "eval $(thefuck $(fc -ln -1))".to_string()),
                ("l".into(), "ls -CF".into()),
                ("la".into(), "ls -A".into()),
                ("ll".into(), "ls -alF".into())
            ]
        );
    }

    #[test]
    fn app_alias() {
        setup();
        let alias = Bash.app_alias("fuck");
        assert!(alias.contains("fuck () {"));
        assert!(Bash.app_alias("FUCK").contains("FUCK () {"));
        assert!(alias.contains("thefuck"));
        assert!(alias.contains("TF_SHELL=bash"));
        assert!(alias.contains("TF_ALIAS=fuck"));
        assert!(alias.contains("PYTHONIOENCODING=utf-8"));
        assert!(alias.contains("TF_SHELL_ALIASES=$(alias)"));
        assert!(alias.contains("history -s $TF_CMD;"));
        settings().borrow_mut().set("alter_history", false);
        assert!(!Bash.app_alias("fuck").contains("history -s $TF_CMD;"));
    }

    #[test]
    fn history() {
        setup();
        let (_dir, path) = write_history("ls\nrm\n");
        set_env("HISTFILE", &path);
        assert_eq!(Bash.get_history(), vec!["ls", "rm"]);
        settings().borrow_mut().set("history_limit", 1);
        assert_eq!(Bash.get_history(), vec!["rm"]);
    }

    #[test]
    fn how_to_configure() {
        setup();
        let dir = TempDir::new();
        set_home(&dir);
        assert!(!Bash.how_to_configure().unwrap().can_configure_automatically);
        std::fs::write(dir.join(".bashrc"), "").unwrap();
        let config = Bash.how_to_configure().unwrap();
        assert!(config.can_configure_automatically);
        assert_eq!(config.content, "eval \"$(thefuck --alias)\"");
        assert_eq!(config.reload, "source ~/.bashrc");
    }

    #[test]
    fn info_and_version_error() {
        setup();
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = calls.clone();
        mock_run(move |spec| {
            seen.borrow_mut().push(spec.args.clone());
            Ok(ProcOutput::with_stdout("3.5.9"))
        });
        assert_eq!(Bash.info(), "Bash 3.5.9");
        assert_eq!(calls.borrow()[0], vec!["bash", "-c", "echo $BASH_VERSION"]);
        mock_run(|_| Err(std::io::Error::other("boom")));
        assert!(Bash.get_version().is_err());
        no_colors();
        capture();
        assert_eq!(Bash.info(), "Bash");
        assert_eq!(capture().1, "[WARN] Could not determine shell version: boom\n");
    }

    #[test]
    fn empty_alias_value_raises() {
        no_memoize();
        set_env("TF_SHELL_ALIASES", "alias x=");
        assert!(crate::exc::catch(|| Bash.get_aliases()).is_err());
    }
}

mod zsh {
    use super::*;

    fn setup() {
        no_memoize();
        set_env(
            "TF_SHELL_ALIASES",
            "fuck='eval $(thefuck $(fc -ln -1 | tail -n 1))'\nl='ls -CF'\nla='ls -A'\nll='ls -alF'",
        );
    }

    #[test]
    fn from_shell_and_aliases() {
        setup();
        for (before, after) in [("fuck", "eval $(thefuck $(fc -ln -1 | tail -n 1))"), ("pwd", "pwd"), ("ll", "ls -alF")]
        {
            assert_eq!(Zsh.from_shell(before), after);
        }
        assert_eq!(Zsh.get_aliases().len(), 4);
        assert_eq!(Zsh.and_(&["ls", "cd"]), "ls && cd");
        assert_eq!(Zsh.or_(&["ls", "cd"]), "ls || cd");
    }

    #[test]
    fn app_alias() {
        setup();
        let alias = Zsh.app_alias("fuck");
        assert!(alias.contains("fuck () {"));
        assert!(Zsh.app_alias("FUCK").contains("FUCK () {"));
        assert!(alias.contains("TF_SHELL=zsh"));
        assert!(alias.contains("TF_ALIAS=fuck"));
        assert!(alias.contains("PYTHONIOENCODING=utf-8"));
        assert!(alias.contains("TF_SHELL_ALIASES=$(alias)"));
    }

    #[test]
    fn history() {
        setup();
        let (_dir, path) = write_history(": 1432613911:0;ls\n: 1432613916:0;rm\n");
        set_env("HISTFILE", &path);
        assert_eq!(Zsh.get_history(), vec!["ls", "rm"]);
    }

    #[test]
    fn info() {
        setup();
        mock_run(|spec| {
            assert_eq!(spec.args, vec!["zsh", "-c", "echo $ZSH_VERSION"]);
            Ok(ProcOutput::with_stdout("3.5.9"))
        });
        assert_eq!(Zsh.info(), "ZSH 3.5.9");
    }

    #[test]
    fn how_to_configure() {
        setup();
        let dir = TempDir::new();
        set_home(&dir);
        std::fs::write(dir.join(".zshrc"), "").unwrap();
        assert!(Zsh.how_to_configure().unwrap().can_configure_automatically);
    }
}

mod tcsh {
    use super::*;

    fn setup() {
        no_memoize();
        mock_run(|spec| {
            if spec.args == ["tcsh", "-ic", "alias"] {
                Ok(ProcOutput::with_stdout("fuck\teval $(thefuck $(fc -ln -1))\nl\tls -CF\nla\tls -A\nll\tls -alF"))
            } else {
                Ok(ProcOutput::with_stdout("tcsh 6.20.00 (Astron) 2016-11-24 (unknown-unknown-bsd44) \n"))
            }
        });
    }

    #[test]
    fn from_shell_and_aliases() {
        setup();
        for (before, after) in
            [("pwd", "pwd"), ("fuck", "eval $(thefuck $(fc -ln -1))"), ("awk", "awk"), ("ll", "ls -alF")]
        {
            assert_eq!(Tcsh.from_shell(before), after);
        }
        assert_eq!(Tcsh.get_aliases().len(), 4);
    }

    #[test]
    fn app_alias() {
        assert!(Tcsh.app_alias("fuck").contains("setenv TF_SHELL tcsh"));
        assert!(Tcsh.app_alias("fuck").contains("alias fuck"));
        assert!(Tcsh.app_alias("FUCK").contains("alias FUCK"));
    }

    #[test]
    fn history() {
        let (_dir, path) = write_history("ls\nrm\n");
        set_env("HISTFILE", &path);
        assert_eq!(Tcsh.get_history(), vec!["ls", "rm"]);
    }

    #[test]
    fn info_and_errors() {
        setup();
        assert_eq!(Tcsh.info(), "Tcsh 6.20.00");
        mock_run(|_| Ok(ProcOutput::with_stdout("\n")));
        assert_eq!(Tcsh.get_version(), Err("list index out of range".to_string()));
    }
}

mod fish {
    use super::*;

    fn setup() {
        no_memoize();
        mock_run_sequence(vec![
            Ok(ProcOutput::with_stdout(
                "cd\nfish_config\nfuck\nfunced\nfuncsave\ngrep\nhistory\nll\nls\nman\nmath\npopd\npushd\nruby",
            )),
            Ok(ProcOutput::with_stdout(
                "alias fish_key_reader /usr/bin/fish_key_reader\nalias g git\nalias alias_with_equal_sign=echo\ninvalid_alias",
            )),
            Ok(ProcOutput::with_stdout("func1\nfunc2")),
            Ok(ProcOutput::with_stdout("")),
        ]);
    }

    #[test]
    fn overridden_aliases() {
        for (key, value) in [
            ("TF_OVERRIDDEN_ALIASES", "cut,git,sed"),
            ("THEFUCK_OVERRIDDEN_ALIASES", "cut,git,sed"),
            ("THEFUCK_OVERRIDDEN_ALIASES", "cut, git, sed"),
            ("THEFUCK_OVERRIDDEN_ALIASES", " cut,\tgit,sed\n"),
            ("THEFUCK_OVERRIDDEN_ALIASES", "\ncut,\n\ngit,\tsed\r"),
        ] {
            unset_env("TF_OVERRIDDEN_ALIASES");
            unset_env("THEFUCK_OVERRIDDEN_ALIASES");
            set_env(key, value);
            let mut overridden = Fish.get_overridden_aliases();
            overridden.sort();
            assert_eq!(overridden, vec!["cd", "cut", "git", "grep", "ls", "man", "open", "sed"]);
        }
    }

    #[test]
    fn from_shell() {
        for (before, after) in [
            ("cd", "cd"),
            ("pwd", "pwd"),
            ("fuck", "fish -ic \"fuck\""),
            ("find", "find"),
            ("funced", "fish -ic \"funced\""),
            ("grep", "grep"),
            ("awk", "awk"),
            ("math \"2 + 2\"", r#"fish -ic "math \"2 + 2\"""#),
            ("man", "man"),
            ("open", "open"),
            ("vim", "vim"),
            ("ll", "fish -ic \"ll\""),
            ("ls", "ls"),
            ("g", "git"),
        ] {
            setup();
            assert_eq!(Fish.from_shell(before), after, "{before}");
        }
    }

    #[test]
    fn basics() {
        assert_eq!(Fish.to_shell("pwd"), "pwd");
        assert_eq!(Fish.and_(&["foo", "bar"]), "foo; and bar");
        assert_eq!(Fish.or_(&["foo", "bar"]), "foo; or bar");
    }

    #[test]
    fn get_aliases() {
        setup();
        let expected: Vec<(String, String)> = [
            ("fish_config", "fish_config"),
            ("fuck", "fuck"),
            ("funced", "funced"),
            ("funcsave", "funcsave"),
            ("history", "history"),
            ("ll", "ll"),
            ("math", "math"),
            ("popd", "popd"),
            ("pushd", "pushd"),
            ("ruby", "ruby"),
            ("fish_key_reader", "/usr/bin/fish_key_reader"),
            ("g", "git"),
            ("alias_with_equal_sign", "echo"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        assert_eq!(Fish.get_aliases(), expected);
        assert_eq!(
            Fish.get_aliases(),
            vec![("func1".to_string(), "func1".to_string()), ("func2".into(), "func2".into())]
        );
    }

    #[test]
    fn app_alias() {
        let alias = Fish.app_alias("fuck");
        assert!(alias.contains("function fuck"));
        assert!(Fish.app_alias("FUCK").contains("function FUCK"));
        assert!(alias.contains("thefuck"));
        assert!(alias.contains("TF_SHELL=fish"));
        assert!(alias.contains("TF_ALIAS=fuck PYTHONIOENCODING"));
        assert!(alias.contains("PYTHONIOENCODING=utf-8 thefuck"));
        assert!(alias.contains(crate::consts::ARGUMENT_PLACEHOLDER));
    }

    #[test]
    fn app_alias_alter_history() {
        settings().borrow_mut().set("alter_history", true);
        assert!(
            Fish.app_alias("FUCK").contains("builtin history delete --exact --case-sensitive -- $fucked_up_command\n")
        );
        assert!(Fish.app_alias("FUCK").contains("builtin history merge\n"));
        settings().borrow_mut().set("alter_history", false);
        assert!(!Fish.app_alias("FUCK").contains("builtin history delete"));
        assert!(!Fish.app_alias("FUCK").contains("builtin history merge"));
    }

    #[test]
    fn history_and_put_to_history() {
        let dir = TempDir::new();
        set_home(&dir);
        let history = dir.join(".config/fish/fish_history");
        std::fs::create_dir_all(dir.join(".config/fish")).unwrap();
        std::fs::write(&history, "- cmd: ls\n  when: 1432613911\n- cmd: rm\n  when: 1432613916\n").unwrap();
        assert_eq!(Fish.get_history(), vec!["ls", "rm"]);
        Fish.put_to_history("echo café");
        let content = std::fs::read_to_string(&history).unwrap();
        assert!(content.contains("- cmd: echo café\n   when: "), "{content}");
    }

    #[test]
    fn version() {
        mock_run(|spec| {
            assert_eq!(spec.args, vec!["fish", "--version"]);
            Ok(ProcOutput::with_stdout("fish, version 3.5.9\n"))
        });
        assert_eq!(Fish.get_version(), Ok("3.5.9".to_string()));
        mock_run(|_| Ok(ProcOutput::with_stdout("\n")));
        assert!(Fish.get_version().is_err());
        mock_run(|_| Err(std::io::Error::other("file not found")));
        assert!(Fish.get_version().is_err());
    }

    #[test]
    fn how_to_configure() {
        let dir = TempDir::new();
        set_home(&dir);
        assert!(!Fish.how_to_configure().unwrap().can_configure_automatically);
        std::fs::create_dir_all(dir.join(".config/fish")).unwrap();
        std::fs::write(dir.join(".config/fish/config.fish"), "").unwrap();
        assert!(Fish.how_to_configure().unwrap().can_configure_automatically);
    }
}

mod powershell {
    use super::*;

    #[test]
    fn basics() {
        assert_eq!(Powershell.and_(&["ls", "cd"]), "(ls) -and (cd)");
        assert!(Powershell.app_alias("fuck").contains("function fuck"));
        assert!(Powershell.app_alias("FUCK").contains("function FUCK"));
        assert!(Powershell.app_alias("fuck").contains("thefuck"));
        assert!(!Powershell.how_to_configure().unwrap().can_configure_automatically);
    }

    #[test]
    fn info_from_powershell() {
        mock_run(|spec| {
            assert_eq!(spec.args, vec!["powershell.exe", "$PSVersionTable.PSVersion"]);
            Ok(ProcOutput::with_stdout(
                "Major  Minor  Build  Revision\n-----  -----  -----  --------\n5      1      17763  316     \n",
            ))
        });
        assert_eq!(Powershell.info(), "PowerShell 5.1.17763.316");
    }

    #[test]
    fn info_from_pwsh() {
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = calls.clone();
        mock_run(move |spec| {
            seen.borrow_mut().push(spec.args[0].clone());
            if spec.args[0] == "powershell.exe" {
                Err(std::io::Error::new(std::io::ErrorKind::NotFound, "missing"))
            } else {
                Ok(ProcOutput::with_stdout("PowerShell 6.1.2\n"))
            }
        });
        assert_eq!(Powershell.info(), "PowerShell 6.1.2");
        assert_eq!(*calls.borrow(), vec!["powershell.exe", "pwsh"]);
    }
}

mod detection {
    use super::*;

    #[test]
    fn by_name_maps_like_the_original() {
        for (name, friendly) in [
            ("bash", "Bash"),
            ("fish", "Fish Shell"),
            ("zsh", "ZSH"),
            ("csh", "Tcsh"),
            ("tcsh", "Tcsh"),
            ("powershell", "PowerShell"),
            ("pwsh", "PowerShell"),
        ] {
            assert_eq!(by_name(name).unwrap().friendly_name(), friendly);
        }
        assert!(by_name("sh").is_none());
    }

    #[test]
    fn tf_shell_env_wins() {
        set_env("TF_SHELL", "fish");
        assert_eq!(get_shell_from_env().unwrap().friendly_name(), "Fish Shell");
        set_env("TF_SHELL", "unknown");
        assert!(get_shell_from_env().is_none());
    }
}
