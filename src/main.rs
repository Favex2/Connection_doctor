use std::net::{SocketAddr, TcpStream};
use std::net::ToSocketAddrs;
use std::time::Duration;

fn main() {
    println!("Connection Doctor v0.1");

    let address: SocketAddr = "1.1.1.1:53".parse().unwrap();
    let internet_ok = TcpStream::connect_timeout(&address, Duration::from_secs(3)).is_ok();
    if internet_ok {
        println!("[OK] Connection to 1.1.1.1 works");
    } else {
        println!("[FAIL] Cannot reach 1.1.1.1");
    }

    let first = "google.com:443".to_socket_addrs().ok().and_then(|mut list| list.next());
    let dns_ok = first.is_some();
    if dns_ok {
        println!("[OK] DNS can find google.com");
    } else {
        println!("[FAIL] DNS cannot find google.com");
    }

    let website_ok = match first {
        Some(site) => TcpStream::connect_timeout(&site, Duration::from_secs(3)).is_ok(),
        None => false,
    };
    if website_ok {
        println!("[OK] Can connect to google.com");
    } else {
        println!("[FAIL] Cannot connect to google.com");
    }
}