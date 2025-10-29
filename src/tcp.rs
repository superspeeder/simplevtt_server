use crate::ADDRS;
use std::error::Error;
use std::sync::Arc;
use tokio::io;
use tokio::io::{copy, split, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::{RootCertStore, ServerConfig};
use tracing::{error, info};

pub async fn tcp_server() -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
    let certs =
        CertificateDer::pem_file_iter("secrets/cert.pem")?.collect::<Result<Vec<_>, _>>()?;

    let key = PrivateKeyDer::from_pem_file("secrets/key.pem")?;

    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)?;

    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind(ADDRS.as_slice()).await?;

    info!("Begin TCP Loop");
    loop {
        let (stream, peer_addr) = listener.accept().await?;
        let acceptor = acceptor.clone();
        let fut = async move {
            let mut stream = acceptor.accept(stream).await?;
            info!("Connection from {:?}", peer_addr);

            let (mut reader, mut writer) = split(stream);
            let n = copy(&mut reader, &mut writer).await?;
            writer.flush().await?;
            println!("Echo: {} - {}", peer_addr, n);

            Ok(()) as io::Result<()>
        };

        tokio::spawn(async move {
            if let Err(err) = fut.await {
                error!("{:?}", err);
            }
        });
    }

    Ok(())
}
