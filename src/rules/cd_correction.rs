//! Port of `thefuck/rules/cd_correction.py`: attempts to spellcheck and correct failed cd commands.

use super::cd_mkdir;
use crate::prelude::*;
use crate::pypath;

const MAX_ALLOWED_DIFF: f64 = 0.6;

/// Returns a list of the child directories of the given parent directory.
fn get_sub_dirs(parent: &str) -> Vec<String> {
    os::listdir(parent)
        .unwrap_or_else(|e| os::raise_listdir(e, parent))
        .into_iter()
        .filter(|child| os::is_dir(&pypath::join(parent, &[child])))
        .collect()
}

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["cd"], |command| {
            let output = command.output().to_lowercase();
            command.script.starts_with("cd ")
                && (output.contains("no such file or directory")
                    || output.contains("cd: can't cd to")
                    || output.contains("does not exist"))
        })
    })
}

/// Attempt to rebuild the path string by spellchecking the directories.
/// If it fails (i.e. no directories are a close enough match), then it
/// defaults to the rules of cd_mkdir.
fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let mut dest: Vec<&str> = pystr::at(command.script_parts(), 1).split(pypath::SEP).collect();
        if pystr::at(&dest, -1).is_empty() {
            dest.pop();
        }

        let mut cwd;
        if pystr::at(&dest, 0).is_empty() {
            cwd = pypath::SEP.to_string();
            dest.remove(0);
        } else {
            cwd = os::getcwd();
        }
        for directory in dest {
            if directory == "." {
                continue;
            } else if directory == ".." {
                cwd = pypath::split(&cwd).0;
                continue;
            }
            let best_matches = get_close_matches_with(directory, &get_sub_dirs(&cwd), None, MAX_ALLOWED_DIFF);
            if let Some(best) = best_matches.first() {
                cwd = pypath::join(&cwd, &[best]);
            } else {
                return cd_mkdir::get_new_command(command);
            }
        }
        format!("cd \"{cwd}\"").into()
    })
}

pub const RULE: RuleDef = RuleDef::new("cd_correction", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for command in [
            cmd("cd foo", "cd: foo: No such file or directory"),
            cmd("cd foo/bar/baz", "cd: foo: No such file or directory"),
            cmd("cd foo/bar/baz", "cd: can't cd to foo/bar/baz"),
            cmd("cd /foo/bar/", "cd: The directory \"/foo/bar/\" does not exist"),
        ] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        for command in [cmd("cd foo", ""), cmd("", "")] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    fn tree() -> TempDir {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.join("projects/thefuck/src")).unwrap();
        std::fs::create_dir_all(dir.join("documents")).unwrap();
        std::fs::write(dir.join("projects/file.txt"), "x").unwrap();
        mock_cwd(&dir.path());
        dir
    }

    #[test]
    #[cfg(unix)]
    fn corrects_relative_path() {
        let dir = tree();
        let root = dir.path();
        assert_eq!(
            get_new_command(&cmd("cd projcts/thefuk/", "cd: projcts/thefuk/: No such file or directory")),
            format!("cd \"{root}/projects/thefuck\"")
        );
        assert_eq!(
            get_new_command(&cmd("cd documnts", "cd: documnts: No such file or directory")),
            format!("cd \"{root}/documents\"")
        );
    }

    #[test]
    #[cfg(unix)]
    fn handles_dot_and_dotdot() {
        let dir = tree();
        let root = dir.path();
        assert_eq!(
            get_new_command(&cmd("cd ./projects/src/../thefuk", "cd: x: No such file or directory")),
            // `src` does not exist directly under `projects`, so it falls back to cd_mkdir
            "mkdir -p ./projects/src/../thefuk && cd ./projects/src/../thefuk"
        );
        assert_eq!(
            get_new_command(&cmd("cd projects/thefuck/../../documnts", "cd: x: No such file or directory")),
            format!("cd \"{root}/documents\"")
        );
    }

    #[test]
    #[cfg(unix)]
    fn absolute_path_and_sudo() {
        let dir = tree();
        let root = dir.path();
        assert_eq!(
            get_new_command(&cmd(&format!("sudo cd {root}/projcts"), "cd: x: No such file or directory")),
            format!("sudo cd \"{root}/projects\"")
        );
    }

    #[test]
    #[cfg(windows)]
    fn splits_on_backslashes_on_windows() {
        let dir = tree();
        let root = dir.path();
        // `/` is not `os.sep`, so the whole argument is spellchecked as one directory.
        assert_eq!(
            get_new_command(&cmd("cd projcts/thefuk/", "cd: x: No such file or directory")),
            format!("cd \"{root}\\projects\"")
        );
        // A trailing backslash makes shlex fail, so the script is split on spaces.
        assert_eq!(
            get_new_command(&cmd("cd projcts\\thefuk\\", "cd: x: No such file or directory")),
            format!("cd \"{root}\\projects\\thefuck\"")
        );
    }

    #[test]
    fn falls_back_to_cd_mkdir() {
        let _dir = tree();
        assert_eq!(
            get_new_command(&cmd("cd qqqqqqq/zzz", "cd: qqqqqqq/zzz: No such file or directory")),
            "mkdir -p qqqqqqq/zzz && cd qqqqqqq/zzz"
        );
    }

    #[test]
    #[should_panic(expected = "IndexError")]
    fn empty_destination_raises_index_error() {
        get_new_command(&cmd("cd ''", ""));
    }
}
