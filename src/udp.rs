use crate::ADDRS;
use crate::bufutil::{ByteBuffer, ByteBufferReader};
use std::error::Error;
use std::mem::MaybeUninit;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use tokio::net::UdpSocket;
use tracing::info;

pub struct UdpMessageHeader {
    pub message_type: u16,
    pub message_length: u16,
    pub timestamp: u64,
}

pub async fn udp_handler() -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
    let udp_socket = UdpSocket::bind(ADDRS.as_slice()).await?;

    info!("Begin UDP Loop");
    'udpsocketloop: loop {
        let mut header_buffer: ByteBuffer<4> = ByteBuffer::new();

        if let Ok((received, from)) = udp_socket.recv_from(header_buffer.as_mut_slice()).await {
            let mut reader = ByteBufferReader::new_from_buffer(&header_buffer);
            let msg_header = UdpMessageHeader {
                message_type: reader.read_u16_be(),
                message_length: reader.read_u16_be(),
                timestamp: reader.read_u64_be(),
            };

            info!(
                "Received Message Header with type {:?} and length {:?} from {:?}.",
                msg_header.message_type, msg_header.message_length, from
            );
        }
    }
}
