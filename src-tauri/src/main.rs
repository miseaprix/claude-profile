use claude_profile::cli;

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Some(cmd) = cli::parse(&args) {
        std::process::exit(cli::run(cmd));
    }
}
