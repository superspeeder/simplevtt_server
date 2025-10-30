use crate::udp::udp_handler;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use tokio::join;
use tokio::net::{TcpListener, UdpSocket};
use crate::tcp::tcp_server;

pub mod bufutil;
pub mod message_encrypt;
pub mod tcp;
pub mod udp;
pub mod message;

pub const ADDRS: [SocketAddr; 2] = [
    SocketAddr::new(IpAddr::V4(Ipv4Addr::from_bits(0)), 40600),
    SocketAddr::new(IpAddr::V6(Ipv6Addr::from_bits(0)), 40600),
];

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
    tracing_subscriber::fmt().with_thread_ids(true).init();

    let udp_handler = tokio::spawn(udp_handler());
    let tcp_server = tokio::spawn(tcp_server());

    let (r1, r2) = join!(udp_handler, tcp_server);
    r1??;
    r2??;

    Ok(())
}
