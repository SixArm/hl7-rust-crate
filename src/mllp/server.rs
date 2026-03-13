use super::stream;
use super::MllpError;
use std::future::Future;
use tokio::net::TcpListener;

/// Start an HL7 MLLP server that accepts connections and calls the handler
/// for each client connection.
///
/// The handler receives an (Hl7Reader, Hl7Writer) pair for each connection.
pub async fn start_hl7_server<F, Fut>(
    host: &str,
    port: u16,
    handler: F,
) -> Result<(), MllpError>
where
    F: Fn(stream::Hl7Reader, stream::Hl7Writer) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<(), MllpError>> + Send + 'static,
{
    let addr = format!("{}:{}", host, port);
    let listener = TcpListener::bind(&addr).await?;

    loop {
        let (socket, _addr) = listener.accept().await?;
        let (reader, writer) = stream::split_stream(socket);
        let fut = handler(reader, writer);
        tokio::spawn(async move {
            if let Err(e) = fut.await {
                eprintln!("MLLP handler error: {}", e);
            }
        });
    }
}
