fn main() {
    let argv: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    let code = thefuck::entrypoints::run(|| thefuck::entrypoints::main::main(&argv));
    std::process::exit(code);
}
