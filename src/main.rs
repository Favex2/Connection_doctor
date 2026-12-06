use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

fn main() {
    println!("Connection Doctor v0.1");
    let address: SocketAddr = "1.1.1.1:53".parse().unwrap();
    let result = TcpStream::connect_timeout(&address, Duration::from_secs(3));
    println!("Result: {:?}", result);
}