use std::env;
use std::process;

use pomo_cli::{start_timer_with_display, Config};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    start_timer_with_display(config.minutes, config.rest_minutes, config.cycles);
}

