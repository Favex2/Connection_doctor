use std::net::{SocketAddr, TcpStream};
use std::net::ToSocketAddrs;
use std::time::Duration;

fn main() {
    println!("Connection Doctor v0.1");
    let address: SocketAddr = "1.1.1.1:53".parse().unwrap();
    let result = TcpStream::connect_timeout(&address, Duration::from_secs(3));
    match result {
        Ok(_) => println!("[OK] Connection to 1.1.1.1 works"),
        Err(_) => println!("[FAIL] Cannot reach 1.1.1.1"),
    }
    match "google.com:443".to_socket_addrs() {
        Ok(_) => println!("[OK] DNS can find google.com"),
        Err(_) => println!("[FAIL] DNS cannot find google.com"),
    }
        let first = "google.com:443".to_socket_addrs().ok().and_then(|mut list| list.next());
    println!("First address: {:?}", first);
        if let Some(site) = first {
        let site_result = TcpStream::connect_timeout(&site, Duration::from_secs(3));
        println!("Website result: {:?}", site_result);
    }
}