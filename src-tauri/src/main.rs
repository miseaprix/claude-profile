// Windows: no console window when opened from the Start menu or at login.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use claude_profile::{cli, gui};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    // --hidden: opened at login, in the menu bar only.
    let hidden = args == ["--hidden"];
    match cli::parse(&args) {
        Some(cmd) if !hidden => {
            // Typed in a shell: write there.
            #[cfg(windows)]
            claude_profile::win::attach_console();
            std::process::exit(cli::run(cmd))
        }
        _ => gui::run(hidden),
    }
}
