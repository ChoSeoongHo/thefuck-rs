//! Port of `thefuck/rules/ifconfig_device_not_found.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["ifconfig"], |command| {
        command.output().contains("error fetching interface information: Device not found")
    })
}

fn get_possible_interfaces() -> Vec<String> {
    let out = os::run(&os::ProcSpec::new(&["ifconfig", "-a"])).unwrap_or_else(|e| os::raise(e));
    out.stdout_lines()
        .iter()
        .filter(|line| !line.is_empty() && *line != "\n" && !line.starts_with(' '))
        .map(|line| line.split(' ').next().expect("split yields at least one item").to_string())
        .collect()
}

fn get_new_command(command: &Command) -> NewCommand {
    let first = command.output().split(' ').next().expect("split yields at least one item");
    let interface = pystr::slice(first, None, Some(-1));
    let possible_interfaces = get_possible_interfaces();
    replace_command(command, &interface, &possible_interfaces).into()
}

pub const RULE: RuleDef = RuleDef::new("ifconfig_device_not_found", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const IFCONFIG_STDOUT: &str = r#"
wlp2s0    Link encap:Ethernet  HWaddr 5c:51:4f:7c:58:5d
          inet addr:192.168.0.103  Bcast:192.168.0.255  Mask:255.255.255.0
          inet6 addr: fe80::be23:69b9:96d2:6d39/64 Scope:Link
          UP BROADCAST RUNNING MULTICAST  MTU:1500  Metric:1
          RX packets:23581604 errors:0 dropped:0 overruns:0 frame:0
          TX packets:17017655 errors:0 dropped:0 overruns:0 carrier:0
          collisions:0 txqueuelen:1000
          RX bytes:16148429061 (16.1 GB)  TX bytes:7067533695 (7.0 GB)
"#;
    fn output(interface: &str) -> String {
        format!("{interface}: error fetching interface information: Device not found")
    }

    fn setup() {
        mock_run_stdout(IFCONFIG_STDOUT);
    }

    #[test]
    fn test_match() {
        setup();
        for (script, out) in [("ifconfig wlan0", output("wlan0")), ("ifconfig -s eth0", output("eth0"))] {
            assert!(match_(&cmd(script, &out)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for (script, out) in [
            ("config wlan0", "wlan0: error fetching interface information: Device not found".to_string()),
            ("ifconfig eth0", String::new()),
        ] {
            assert!(!match_(&cmd(script, &out)), "{script}");
        }
    }

    #[test]
    fn test_get_new_comman() {
        setup();
        for (script, result) in [("ifconfig wlan0", "ifconfig wlp2s0"), ("ifconfig -s wlan0", "ifconfig -s wlp2s0")] {
            assert_eq!(get_new_command(&cmd(script, &output("wlan0"))), vec![result], "{script}");
        }
    }
}
