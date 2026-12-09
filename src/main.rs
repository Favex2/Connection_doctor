use std::net::{SocketAddr, TcpStream};
use std::net::ToSocketAddrs;
use std::time::Duration;

fn main() {
    println!("Connection Doctor v0.3");

    let args: Vec<String> = std::env::args().collect();
    let site_name = args.get(1).map(|s| s.as_str()).unwrap_or("google.com");
    let site_address = format!("{}:443", site_name);

    let doors = ["1.1.1.1:53", "1.1.1.1:443", "8.8.8.8:53"];
    let internet_ok = doors.iter().any(|door| {
        let address: SocketAddr = door.parse().unwrap();
        TcpStream::connect_timeout(&address, Duration::from_secs(3)).is_ok()
    });
    if internet_ok {
        println!("[OK] Connection to the internet works");
    } else {
        println!("[FAIL] Cannot reach the internet (tried 3 addresses)");
    }

    let first = site_address.to_socket_addrs().ok().and_then(|mut list| list.next());
    let dns_ok = first.is_some();
    if dns_ok {
        println!("[OK] DNS can find {}", site_name);
    } else {
        println!("[FAIL] DNS cannot find {}", site_name);
    }

    let website_ok = match first {
        Some(site) => TcpStream::connect_timeout(&site, Duration::from_secs(3)).is_ok(),
        None => false,
    };
    if website_ok {
        println!("[OK] Can connect to {}", site_name);
    } else {
        println!("[FAIL] Cannot connect to {}", site_name);
    }

    println!();
    if !internet_ok {
        println!("Diagnosis: your connection to the internet is broken. Check your Wi-Fi or router.");
    } else if !dns_ok {
        println!("Diagnosis: the internet works, but DNS does not. Try another DNS server.");
    } else if !website_ok {
        println!("Diagnosis: the internet and DNS work, but {} cannot be reached. It may be blocked.", site_name);
    } else {
        println!("Diagnosis: everything works.");
    }
}