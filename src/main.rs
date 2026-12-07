use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

fn main() {
    println!("Connection Doctor v0.1");
        let router: SocketAddr = "172.24.0.1:53".parse().unwrap();
    let router_result = TcpStream::connect_timeout(&router, Duration::from_secs(3));
    println!("Router result: {:?}", router_result);
    let address: SocketAddr = "1.1.1.1:53".parse().unwrap();
    let result = TcpStream::connect_timeout(&address, Duration::from_secs(3));
    match result {
        Ok(_) => println!("[OK] Connection to 1.1.1.1 works"),
        Err(_) => println!("[FAIL] Cannot reach 1.1.1.1"),
    }
}