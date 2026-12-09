fn main() {
    thefuck::system::init_output();
    let code = thefuck::entrypoints::run(thefuck::entrypoints::not_configured::main);
    std::process::exit(code);
}
