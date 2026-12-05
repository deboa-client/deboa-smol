use crate::{
    client::http::conn::{BaseHttpConnection, Http1Connection},
    rt::stream::SmolStream,
};
use deboa::{
    Result,
    conn::{HttpConnection, ProtoConnection},
    errors::{ConnectionError, DeboaError},
    request::Http1Request,
};
use http::version::Version;
use hyper::client::conn::http1::handshake;
use smol_hyper::rt::FuturesIo;

impl HttpConnection for Http1Connection {
    type Sender = Http1Request;
    fn sender(&mut self) -> &mut Self::Sender {
        &mut self.sender
    }
}

impl ProtoConnection for Http1Connection {
    type Connection = Http1Connection;
    type RuntimeStream = SmolStream;

    #[inline]
    fn protocol_version(&self) -> Version {
        Version::HTTP_11
    }

    async fn connect(stream: Self::RuntimeStream) -> Result<Self::Connection> {
        let (sender, conn) = handshake(FuturesIo::new(stream))
            .await
            .map_err(|e| {
                DeboaError::Connection(ConnectionError::Handshake { message: e.to_string() })
            })?;

        let handle = smol::spawn(async move {
            conn.with_upgrades()
                .await
                .map_err(|e| {
                    DeboaError::Connection(ConnectionError::Tcp { message: e.to_string() })
                })
        });

        Ok(BaseHttpConnection::new(sender, handle))
    }
}
