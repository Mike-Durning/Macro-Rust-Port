use super::handlers::Error;
use crate::shutdown::Shutdown;
use axum::{Extension, Json};

pub async fn request(
    Extension(shutdown): Extension<Shutdown>,
    Json(()): Json<()>,
) -> Result<Json<()>, Error> {
    #[cfg(feature = "development")]
    if crate::development::active() {
        tokio::task::spawn_blocking(crate::development::watcher::stop)
            .await
            .map_err(|error| Error(error.into()))?
            .map_err(Error)?;
    }
    // Axum drains the current response before graceful shutdown completes.
    shutdown.request();
    Ok(Json(()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, middleware, routing::post};
    use std::{
        io::{Read, Write},
        net::{SocketAddr, TcpStream},
        time::Duration,
    };

    #[tokio::test]
    async fn guarded_shutdown_finishes_its_response_and_closes_the_listener() {
        let shutdown = Shutdown::new();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let router = Router::new()
            .route("/api/shutdown", post(request))
            .layer(Extension(shutdown.clone()))
            .layer(middleware::from_fn(super::super::guard::local_request));
        let server = tokio::spawn(async move {
            axum::serve(listener, router)
                .with_graceful_shutdown(shutdown.requested())
                .await
                .unwrap();
        });
        tokio::task::spawn_blocking(move || {
            let wrong_origin = send(address, "http://example.com", true, "null");
            assert!(wrong_origin.starts_with("HTTP/1.1 403"));
            let missing_header = send(address, "http://127.0.0.1:3401", false, "null");
            assert!(missing_header.starts_with("HTTP/1.1 403"));
            let arbitrary_payload = send(address, "http://127.0.0.1:3401", true, "{}");
            assert!(arbitrary_payload.starts_with("HTTP/1.1 422"));
            let acknowledged = send(address, "http://127.0.0.1:3401", true, "null");
            assert!(acknowledged.starts_with("HTTP/1.1 200"));
            assert!(acknowledged.ends_with("\r\n\r\nnull"));
        })
        .await
        .unwrap();
        tokio::time::timeout(Duration::from_secs(2), server)
            .await
            .unwrap()
            .unwrap();
        assert!(TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err());
    }

    fn send(address: SocketAddr, origin: &str, header: bool, body: &str) -> String {
        let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(1)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let header = if header {
            "X-MacroPad-Request: 1\r\n"
        } else {
            ""
        };
        write!(stream,
            "POST /api/shutdown HTTP/1.1\r\nHost: 127.0.0.1:3401\r\nOrigin: {origin}\r\n{header}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }
}
