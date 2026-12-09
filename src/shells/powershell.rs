use super::{Shell, ShellConfiguration, VersionResult, read_stdout};
use crate::pystr;

pub struct Powershell;

impl Shell for Powershell {
    fn key(&self) -> &'static str {
        "powershell"
    }

    fn friendly_name(&self) -> &'static str {
        "PowerShell"
    }

    fn app_alias(&self, alias_name: &str) -> String {
        format!(
            "function {alias_name} {{\n    $history = (Get-History -Count 1).CommandLine;\n    if (-not [string]::IsNullOrWhiteSpace($history)) {{\n        $fuck = $(thefuck $args $history);\n        if (-not [string]::IsNullOrWhiteSpace($fuck)) {{\n            if ($fuck.StartsWith(\"echo\")) {{ $fuck = $fuck.Substring(5); }}\n            else {{ iex \"$fuck\"; }}\n        }}\n    }}\n    [Console]::ResetColor() \n}}\n"
        )
    }

    fn and_(&self, commands: &[&str]) -> String {
        commands.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join(" -and ")
    }

    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        Some(ShellConfiguration {
            content: "iex \"$(thefuck --alias)\"".into(),
            path: "$profile".into(),
            reload: ". $profile".into(),
            can_configure_automatically: false,
        })
    }

    fn get_version(&self) -> VersionResult {
        match read_stdout(&["powershell.exe", "$PSVersionTable.PSVersion"]) {
            Ok(out) => {
                let lines: Vec<&str> = pystr::rstrip(&out).split('\n').collect();
                Ok(pystr::split_ws(lines.last().expect("split yields one item")).join("."))
            }
            Err(_) => {
                let out = read_stdout(&["pwsh", "--version"])?;
                pystr::split_ws(&out).last().map(|s| s.to_string()).ok_or_else(|| "list index out of range".to_string())
            }
        }
    }
}
