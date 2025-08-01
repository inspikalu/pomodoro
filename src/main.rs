use std::{env, process, time::Duration};
use notify_rust::Notification;
use tokio_js_set_interval::set_timeout;

#[tokio::main]
async fn main() {
    let mut arguments = env::args();

    arguments.next(); // Skip program name

    let mode = match arguments.next() {
        Some(s) => match s.to_lowercase().as_str() {
            "work" => "work",
            "break" => "break",
            _ => {
                eprintln!("Please use either 'work' or 'break'");
                process::exit(1);
            }
        },
        None => {
            eprintln!("Please input a valid mode argument");
            process::exit(1);
        }
    };

    let time_in_minutes = match mode {
        // "work" => 60,
        // "break" => 20,
        "work" => 6,
        "break" => 2,
        _ => {
            eprintln!("Invalid mode argument");
            process::exit(1);
        }
    };

    println!("Starting a timer for {mode}. Timer will be done in {time_in_minutes} minutes");
    let _ = Notification::new()
        .summary(&format!("Timer started for {}", mode.to_uppercase()))
        .timeout(0)
        .show();
    let time_in_milliseconds = time_in_minutes * 60_000;

    set_timeout!( move ||
        {
            let mode = mode.to_string();
            Notification::new()
                .summary(&format!("{} Timer Completed", mode.to_uppercase()))
                .body(&format!("The {} session has ended after {} minutes.", mode, &time_in_minutes))
                .icon("clock")
                .timeout(0)
                .show()
                .expect("Failed to send notification");
            println!("Timer for {mode} completed!");
        },
        time_in_milliseconds
    );

    tokio::time::sleep(Duration::from_millis(time_in_milliseconds as u64 + 3)).await;

    println!("The mode is {mode}");
}
