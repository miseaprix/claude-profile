use claude_profile::{cli, gui};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    // --hidden: opened at login, in the menu bar only.
    let hidden = args == ["--hidden"];
    match cli::parse(&args) {
        Some(cmd) if !hidden => std::process::exit(cli::run(cmd)),
        _ => gui::run(hidden),
    }
}
