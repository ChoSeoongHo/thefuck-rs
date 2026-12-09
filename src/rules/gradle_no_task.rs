//! Port of `thefuck/rules/gradle_no_task.py`.

use crate::prelude::*;

const REGEX: &str = r"Task '(.*)' (is ambiguous|not found)";

fn match_(command: &Command) -> bool {
    for_app(command, &["gradle", "gradlew"], |command| !pyre::findall_groups(REGEX, command.output()).is_empty())
}

fn get_all_tasks(gradle: &str) -> Vec<String> {
    let out = os::run(&os::ProcSpec::new(&[gradle, "tasks"])).unwrap_or_else(|e| os::raise(e));
    let mut should_yield = false;
    let mut tasks = Vec::new();
    for line in out.stdout_lines() {
        let line = pystr::strip(&line);
        if line.starts_with("----") {
            should_yield = true;
            continue;
        }

        if pystr::strip(line).is_empty() {
            should_yield = false;
            continue;
        }

        if should_yield && !line.starts_with("All tasks runnable from root project") {
            tasks.push(line.split(' ').next().expect("split yields at least one item").to_string());
        }
    }
    tasks
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall_groups(REGEX, command.output());
    let wrong_task = pystr::at(pystr::at(&found, 0), 0);
    let all_tasks = get_all_tasks(pystr::at(command.script_parts(), 0));
    replace_command(command, wrong_task, &all_tasks).into()
}

pub const RULE: RuleDef = RuleDef::new("gradle_no_task", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GRADLE_TASKS: &str = r#"
:tasks

------------------------------------------------------------
All tasks runnable from root project
------------------------------------------------------------

Android tasks
-------------
androidDependencies - Displays the Android dependencies of the project.
signingReport - Displays the signing info for each variant.
sourceSets - Prints out all the source sets defined in this project.

Build tasks
-----------
assemble - Assembles all variants of all applications and secondary packages.
assembleAndroidTest - Assembles all the Test applications.
assembleDebug - Assembles all Debug builds.
assembleRelease - Assembles all Release builds.
build - Assembles and tests this project.
buildDependents - Assembles and tests this project and all projects that depend on it.
buildNeeded - Assembles and tests this project and all projects it depends on.
compileDebugAndroidTestSources
compileDebugSources
compileDebugUnitTestSources
compileReleaseSources
compileReleaseUnitTestSources
extractDebugAnnotations - Extracts Android annotations for the debug variant into the archive file
extractReleaseAnnotations - Extracts Android annotations for the release variant into the archive file
mockableAndroidJar - Creates a version of android.jar that's suitable for unit tests.

Build Setup tasks
-----------------
init - Initializes a new Gradle build. [incubating]
wrapper - Generates Gradle wrapper files. [incubating]

Help tasks
----------
components - Displays the components produced by root project 'org.rerenderer_example.snake'. [incubating]
dependencies - Displays all dependencies declared in root project 'org.rerenderer_example.snake'.
dependencyInsight - Displays the insight into a specific dependency in root project 'org.rerenderer_example.snake'.
help - Displays a help message.
model - Displays the configuration model of root project 'org.rerenderer_example.snake'. [incubating]
projects - Displays the sub-projects of root project 'org.rerenderer_example.snake'.
properties - Displays the properties of root project 'org.rerenderer_example.snake'.
tasks - Displays the tasks runnable from root project 'org.rerenderer_example.snake' (some of the displayed tasks may belong to subprojects).

Install tasks
-------------
installDebug - Installs the Debug build.
installDebugAndroidTest - Installs the android (on device) tests for the Debug build.
installRelease - Installs the Release build.
uninstallAll - Uninstall all applications.
uninstallDebug - Uninstalls the Debug build.
uninstallDebugAndroidTest - Uninstalls the android (on device) tests for the Debug build.
uninstallRelease - Uninstalls the Release build.

React tasks
-----------
bundleDebugJsAndAssets - bundle JS and assets for Debug.
bundleReleaseJsAndAssets - bundle JS and assets for Release.

Verification tasks
------------------
check - Runs all checks.
clean - Deletes the build directory.
connectedAndroidTest - Installs and runs instrumentation tests for all flavors on connected devices.
connectedCheck - Runs all device checks on currently connected devices.
connectedDebugAndroidTest - Installs and runs the tests for debug on connected devices.
deviceAndroidTest - Installs and runs instrumentation tests using all Device Providers.
deviceCheck - Runs all device checks using Device Providers and Test Servers.
lint - Runs lint on all variants.
lintDebug - Runs lint on the Debug build.
lintRelease - Runs lint on the Release build.
test - Run unit tests for all variants.
testDebugUnitTest - Run unit tests for the debug build.
testReleaseUnitTest - Run unit tests for the release build.

Other tasks
-----------
assembleDefault
copyDownloadableDepsToLibs
jarDebugClasses
jarReleaseClasses

To see all tasks and more detail, run gradlew tasks --all

To see more detail about a task, run gradlew help --task <task>

BUILD SUCCESSFUL

Total time: 1.936 secs
"#;
    const OUTPUT_NOT_FOUND: &str = r#"

FAILURE: Build failed with an exception.

* What went wrong:
Task '{}' not found in root project 'org.rerenderer_example.snake'.

* Try:
Run gradlew tasks to get a list of available tasks. Run with --stacktrace option to get the stack trace. Run with --info or --debug option to get more log output.
"#;
    const OUTPUT_AMBIGUOUS: &str = r#"

FAILURE: Build failed with an exception.

* What went wrong:
Task '{}' is ambiguous in root project 'org.rerenderer_example.snake'. Candidates are: 'assembleRelease', 'assembleReleaseUnitTest'.

* Try:
Run gradlew tasks to get a list of available tasks. Run with --stacktrace option to get the stack trace. Run with --info or --debug option to get more log output.
"#;
    fn output_not_found(task: &str) -> String {
        OUTPUT_NOT_FOUND.replace("{}", task)
    }

    fn output_ambiguous(task: &str) -> String {
        OUTPUT_AMBIGUOUS.replace("{}", task)
    }

    fn setup() {
        mock_run_stdout(GRADLE_TASKS);
    }

    #[test]
    fn test_match() {
        setup();
        for (script, output) in [
            ("./gradlew assembler", output_ambiguous("assembler")),
            ("./gradlew instar", output_not_found("instar")),
            ("gradle assembler", output_ambiguous("assembler")),
            ("gradle instar", output_not_found("instar")),
        ] {
            assert!(match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for (script, output) in [
            ("./gradlew assemble", String::new()),
            ("gradle assemble", String::new()),
            ("npm assembler", output_ambiguous("assembler")),
            ("npm instar", output_not_found("instar")),
        ] {
            assert!(!match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        setup();
        for (script, output, result) in [
            ("./gradlew assembler", output_ambiguous("assembler"), "./gradlew assemble"),
            ("./gradlew instardebug", output_not_found("instardebug"), "./gradlew installDebug"),
            ("gradle assembler", output_ambiguous("assembler"), "gradle assemble"),
            ("gradle instardebug", output_not_found("instardebug"), "gradle installDebug"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output)).into_vec()[0], result, "{script}");
        }
    }
}
