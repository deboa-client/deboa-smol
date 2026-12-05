use crate::{
    client::http::conn::{BaseHttpConnection, Http2Connection},
    rt::{executor::SmolExecutor, stream::SmolStream},
};
use deboa::{
    Result,
    conn::{HttpConnection, ProtoConnection},
    errors::{ConnectionError, DeboaError},
    request::Http2Request,
};
use http::version::Version;
use hyper::client::conn::http2::handshake;
use smol_hyper::rt::FuturesIo;

impl HttpConnection for Http2Connection {
    type Sender = Http2Request;
    fn sender(&mut self) -> &mut Self::Sender {
        &mut self.sender
    }
}

impl ProtoConnection for Http2Connection {
    type Connection = Http2Connection;
    type RuntimeStream = SmolStream;

    #[inline]
    fn protocol_version(&self) -> Version {
        Version::HTTP_2
    }

    async fn connect(stream: Self::RuntimeStream) -> Result<Self::Connection> {
        let (sender, conn) = handshake(SmolExecutor::new(), FuturesIo::new(stream))
            .await
            .map_err(|e| {
                DeboaError::Connection(ConnectionError::Handshake { message: e.to_string() })
            })?;

        let handle = smol::spawn(async move {
            conn.await
                .map_err(|e| {
                    DeboaError::Connection(ConnectionError::Tcp { message: e.to_string() })
                })
        });

        Ok(BaseHttpConnection::new(sender, handle))
    }
}
