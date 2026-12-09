//! Rust side of the differential check (`dev/differential/run.sh`): evaluates every bundled
//! rule on every corpus command and prints results in the format of `rules_py.py`.
use serde_json::{Value, json};
use std::io::{BufRead, BufWriter, Write};
use thefuck::exc;
use thefuck::rules::RULES;
use thefuck::types::{Command, NewCommand};

fn exc_value(e: exc::Exception) -> Value {
    let kind = e.message.split(':').next().unwrap_or("").trim().to_string();
    json!(["EXC", kind, e.message])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let corpus: Vec<(String, Option<String>)> = std::io::BufReader::new(std::fs::File::open(&args[1]).unwrap())
        .lines()
        .map(|l| {
            let v: Value = serde_json::from_str(&l.unwrap()).unwrap();
            (v["script"].as_str().unwrap().to_string(), v["output"].as_str().map(str::to_string))
        })
        .collect();
    let only = args.get(2).filter(|s| !s.is_empty()).map(|s| s.split(',').map(str::to_string).collect::<Vec<_>>());
    let mut out = BufWriter::new(std::io::stdout().lock());
    for rule in RULES {
        if let Some(only) = &only
            && !only.iter().any(|n| n == rule.name)
        {
            continue;
        }
        let enabled = exc::catch(rule.enabled_by_default).map(|b| json!(b)).unwrap_or_else(exc_value);
        let meta = json!({"enabled": enabled, "priority": rule.priority, "requires_output": rule.requires_output, "side_effect": rule.side_effect.is_some()});
        writeln!(out, "{}\tMETA\t{}", rule.name, meta).unwrap();
        for (i, (script, output)) in corpus.iter().enumerate() {
            if output.is_none() && rule.requires_output {
                continue;
            }
            let command = Command::with_output(script.clone(), output.clone());
            let (m, g) = match exc::catch(|| (rule.match_)(&command)) {
                Err(e) => (exc_value(e), Value::Null),
                Ok(false) => (json!(false), Value::Null),
                Ok(true) => {
                    let g = match exc::catch(|| (rule.get_new_command)(&command)) {
                        Ok(NewCommand::One(s)) => json!(["S", s]),
                        Ok(NewCommand::Many(v)) => json!(["L", v]),
                        Ok(NewCommand::PyNone) => json!(["O", "None"]),
                        Err(e) => exc_value(e),
                    };
                    (json!(true), g)
                }
            };
            if m != json!(false) {
                writeln!(out, "{}\t{}\t{}\t{}", rule.name, i, m, g).unwrap();
            }
        }
    }
}
