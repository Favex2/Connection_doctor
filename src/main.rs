use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const VERSION: &str = "0.4";
const TEST_ADDRESSES: [&str; 3] = ["1.1.1.1:53", "1.1.1.1:443", "8.8.8.8:53"];

fn can_connect(address: &SocketAddr) -> bool {
    TcpStream::connect_timeout(address, Duration::from_secs(3)).is_ok()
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

fn print_help() {
    println!("Connection Doctor v{}", VERSION);
    println!("Finds out where your internet connection is broken.");
    println!();
    println!("Usage: connection_doctor [WEBSITE]");
    println!();
    println!("  WEBSITE   the site to check, for example github.com");
    println!("            (default: google.com)");
    println!("  --help    show this text");
    println!();
    println!("Exit code: 0 if everything works, 1 if something is broken.");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }
    let site = args.get(1).map(|s| s.as_str()).unwrap_or("google.com");

    println!("Connection Doctor v{}", VERSION);

    let start = Instant::now();
    let internet_ok = TEST_ADDRESSES
        .iter()
        .filter_map(|text| text.parse::<SocketAddr>().ok())
        .any(|address| can_connect(&address));
    print_result(
        internet_ok,
        "Connection to the internet works",
        "Cannot reach the internet (tried 3 addresses)",
        start,
    );

    let start = Instant::now();
    let target = format!("{}:443", site);
    let first = target.to_socket_addrs().ok().and_then(|mut list| list.next());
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
}