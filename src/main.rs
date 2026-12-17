use chrono::{DateTime, Local};
use std::fs::OpenOptions;
use std::io::Write;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

const VERSION: &str = "0.4";
const TEST_ADDRESSES: [&str; 3] = ["1.1.1.1:53", "1.1.1.1:443", "8.8.8.8:53"];
const WATCH_SECONDS: u64 = 60;
const LOG_FILE: &str = "connection_doctor.log";

fn can_connect(address: &SocketAddr) -> bool {
    TcpStream::connect_timeout(address, Duration::from_secs(3)).is_ok()
}

fn internet_works() -> bool {
    TEST_ADDRESSES
        .iter()
        .filter_map(|text| text.parse::<SocketAddr>().ok())
        .any(|address| can_connect(&address))
}

fn find_address(site: &str) -> Option<SocketAddr> {
    format!("{}:443", site)
        .to_socket_addrs()
        .ok()
        .and_then(|mut list| list.next())
}

fn print_result(ok: bool, good: &str, bad: &str, start: Instant) {
    let ms = start.elapsed().as_millis();
    if ok {
        println!("[OK] {} ({} ms)", good, ms);
    } else {
        println!("[FAIL] {} ({} ms)", bad, ms);
    }
}

fn diagnosis(internet_ok: bool, dns_ok: bool, website_ok: bool, site: &str) -> String {
    if !internet_ok {
        "your connection to the internet is broken. Check your Wi-Fi or router.".to_string()
    } else if !dns_ok {
        "the internet works, but DNS does not. Try another DNS server.".to_string()
    } else if !website_ok {
        format!("the internet and DNS work, but {} cannot be reached. It may be blocked.", site)
    } else {
        "everything works.".to_string()
    }
}

// What is broken right now, or None if the connection works.
fn problem_now(site: &str) -> Option<&'static str> {
    if !internet_works() {
        Some("no internet")
    } else if find_address(site).is_none() {
        Some("DNS not working")
    } else {
        None
    }
}

fn format_duration(seconds: i64) -> String {
    if seconds < 60 {
        format!("{} s", seconds)
    } else if seconds < 3600 {
        format!("{} min", seconds / 60)
    } else {
        format!("{} h {} min", seconds / 3600, seconds % 3600 / 60)
    }
}

// Decides what to write in the log after a check.
// Returns None when nothing changed since the last check.
fn log_entry(
    down_since: Option<DateTime<Local>>,
    problem: Option<&str>,
    now: DateTime<Local>,
) -> Option<String> {
    match (down_since, problem) {
        (None, Some(reason)) => Some(format!("DOWN {}", reason)),
        (Some(start), None) => {
            let seconds = (now - start).num_seconds();
            Some(format!("UP after {}", format_duration(seconds)))
        }
        _ => None,
    }
}

// Prints the line and adds it to the log file.
fn write_log(now: DateTime<Local>, text: &str) {
    let line = format!("{} {}", now.format("%Y-%m-%d %H:%M:%S"), text);
    println!("{}", line);
    let file = OpenOptions::new().create(true).append(true).open(LOG_FILE);
    if let Err(error) = file.and_then(|mut file| writeln!(file, "{}", line)) {
        eprintln!("Cannot write to {}: {}", LOG_FILE, error);
    }
}

// Never returns: checks the connection until the user presses Ctrl+C.
fn watch(site: &str) -> ! {
    println!("Connection Doctor v{}", VERSION);
    println!("Checking every {} seconds. Drops are saved to {}.", WATCH_SECONDS, LOG_FILE);
    println!("Press Ctrl+C to stop.");
    println!();
    write_log(Local::now(), &format!("START checking every {} s", WATCH_SECONDS));

    let mut down_since: Option<DateTime<Local>> = None;
    loop {
        let problem = problem_now(site);
        let now = Local::now();
        if let Some(text) = log_entry(down_since, problem, now) {
            write_log(now, &text);
        }
        down_since = match problem {
            Some(_) => down_since.or(Some(now)),
            None => None,
        };
        thread::sleep(Duration::from_secs(WATCH_SECONDS));
    }
}

fn print_help() {
    println!("Connection Doctor v{}", VERSION);
    println!("Finds out where your internet connection is broken.");
    println!();
    println!("Usage: connection_doctor [WEBSITE]");
    println!("       connection_doctor --watch [WEBSITE]");
    println!();
    println!("  WEBSITE   the site to check, for example github.com");
    println!("            (default: google.com)");
    println!("  --watch   check every {} seconds and save each drop", WATCH_SECONDS);
    println!("            to {} (stop with Ctrl+C)", LOG_FILE);
    println!("  --help    show this text");
    println!();
    println!("Exit code: 0 if everything works, 1 if something is broken.");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }
    let site = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(|s| s.as_str())
        .unwrap_or("google.com");

    if args.iter().any(|a| a == "--watch") {
        watch(site);
    }

    println!("Connection Doctor v{}", VERSION);

    let start = Instant::now();
    let internet_ok = internet_works();
    print_result(
        internet_ok,
        "Connection to the internet works",
        "Cannot reach the internet (tried 3 addresses)",
        start,
    );

    let start = Instant::now();
    let first = find_address(site);
    let dns_ok = first.is_some();
    print_result(
        dns_ok,
        &format!("DNS can find {}", site),
        &format!("DNS cannot find {}", site),
        start,
    );

    let start = Instant::now();
    let website_ok = first.is_some_and(|address| can_connect(&address));
    print_result(
        website_ok,
        &format!("Can connect to {}", site),
        &format!("Cannot connect to {}", site),
        start,
    );

    println!();
    println!("Diagnosis: {}", diagnosis(internet_ok, dns_ok, website_ok, site));

    if internet_ok && dns_ok && website_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeDelta;

    #[test]
    fn everything_works() {
        assert_eq!(diagnosis(true, true, true, "google.com"), "everything works.");
    }

    #[test]
    fn internet_broken() {
        let text = diagnosis(false, false, false, "google.com");
        assert!(text.contains("connection to the internet is broken"));
    }

    #[test]
    fn dns_broken() {
        let text = diagnosis(true, false, false, "google.com");
        assert!(text.contains("DNS does not"));
    }

    #[test]
    fn website_blocked() {
        let text = diagnosis(true, true, false, "github.com");
        assert!(text.contains("github.com cannot be reached"));
    }

    #[test]
    fn short_drop_in_seconds() {
        assert_eq!(format_duration(45), "45 s");
    }

    #[test]
    fn drop_in_minutes() {
        assert_eq!(format_duration(7 * 60 + 30), "7 min");
    }

    #[test]
    fn drop_in_hours() {
        assert_eq!(format_duration(3 * 3600 + 12 * 60), "3 h 12 min");
    }

    #[test]
    fn going_down_is_logged() {
        let now = Local::now();
        let entry = log_entry(None, Some("no internet"), now);
        assert_eq!(entry, Some("DOWN no internet".to_string()));
    }

    #[test]
    fn coming_back_shows_how_long() {
        let start = Local::now();
        let now = start + TimeDelta::minutes(7);
        let entry = log_entry(Some(start), None, now);
        assert_eq!(entry, Some("UP after 7 min".to_string()));
    }

    #[test]
    fn no_change_is_not_logged() {
        let now = Local::now();
        assert_eq!(log_entry(None, None, now), None);
        assert_eq!(log_entry(Some(now), Some("no internet"), now), None);
    }
}
