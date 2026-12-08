use std::io::Write;
use std::thread;
use std::time::{Duration, Instant};

pub struct Config {
    pub minutes: u64,
    pub rest_minutes: u64,
    pub cycles: u64,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 4 {
            return Err("Not enough arguments");
        }

        let minutes = args[1]
            .parse::<u64>()
            .map_err(|_| "Minutes must be a valid number")?;
        let rest_minutes = args[2]
            .parse::<u64>()
            .map_err(|_| "Minutes must be a valid number")?;
        let cycles = args[3]
            .parse::<u64>()
            .map_err(|_| "Cycles must be a valid number")?;

        if minutes == 0 || rest_minutes == 0 || cycles == 0 {
            return Err("Minutes or cycles cannot be zero value!");
        }

        Ok(Config {
            minutes,
            rest_minutes,
            cycles,
        })
    }
}

fn counting(label: &str, seconds: u64) {
    println!("{}", label);
    let start_time = Instant::now();

    loop {
        let elapsed = start_time.elapsed().as_secs();
        let remaining = seconds.saturating_sub(elapsed);

        if remaining == 0 {
            print!("\r00:00 remaining");
            break;
        }

        let mins = remaining / 60;
        let secs = remaining % 60;

        print!("\r{:02}:{:02} remaining", mins, secs);
        std::io::stdout().flush().unwrap();

        thread::sleep(Duration::from_secs(1));
    }

    println!("\nTime's up! ⏰");
}

pub fn start_timer_with_display(minutes: u64, rest_minutes: u64, cycles: u64) {
    let work_seconds = minutes * 60;
    let rest_seconds = rest_minutes * 60;

    for cycle in 1..=cycles {
        println!("Cycle {}/{}", cycle, cycles);
        counting("Work session", work_seconds);

        if cycle < cycles {
            counting("Rest session", rest_seconds);
        }
    }

    println!("Deep work is done! Cycles: {}", cycles);
}

