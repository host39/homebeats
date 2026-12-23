//! The port that the page talks to. iOS closes it while the app sleeps, and the page keeps its
//! address, so it opens again under the same number.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::serve::Listener;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio::time::sleep;

const RETRY_INTERVAL: Duration = Duration::from_millis(500);

pub struct Loopback {
    address: SocketAddr,
    /// `None` until the port is open again.
    listener: Option<TcpListener>,
    check: Arc<Notify>,
}

impl Loopback {
    /// Takes a free port. A notice to `check` opens it again if it no longer answers.
    pub async fn open(check: Arc<Notify>) -> io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        Ok(Self {
            address: listener.local_addr()?,
            listener: Some(listener),
            check,
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Listener for Loopback {
    type Io = TcpStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (TcpStream, SocketAddr) {
        loop {
            let Some(listener) = &self.listener else {
                match TcpListener::bind(self.address).await {
                    Ok(listener) => self.listener = Some(listener),
                    Err(error) => {
                        tracing::warn!(error = %error, "device.port.open.failed");
                        sleep(RETRY_INTERVAL).await;
                    }
                }
                continue;
            };
            tokio::select! {
                accepted = listener.accept() => match accepted {
                    Ok(connection) => return connection,
                    Err(error) => {
                        tracing::warn!(error = %error, "device.port.closed");
                        self.listener = None;
                        sleep(RETRY_INTERVAL).await;
                    }
                },
                () = self.check.notified() => {
                    if TcpStream::connect(self.address).await.is_err() {
                        self.listener = None;
                    }
                }
            }
        }
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_closed_port_opens_under_the_same_number() {
        let mut port = Loopback::open(Arc::default()).await.expect("a port");
        let address = port.address();
        port.listener = None;
        assert!(TcpStream::connect(address).await.is_err());
        let accepting = tokio::spawn(async move { port.accept().await });
        while TcpStream::connect(address).await.is_err() {
            sleep(Duration::from_millis(10)).await;
        }
        accepting.await.expect("a connection");
    }
}
