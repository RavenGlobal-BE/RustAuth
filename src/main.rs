pub mod postgres;

use axum::{
    routing::get,
    routing::post,
    http::HeaderMap,
    Router,
};
use tokio::net::TcpListener;

async fn echo(header: HeaderMap, body: String) -> String {
    let authorization = header.get(axum::http::header::AUTHORIZATION);
    format!("Body\n{body}\n\nAuthorization\n{:#?}", authorization)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/test", post(echo));

    let listener = match TcpListener::bind("0.0.0.0:3000").await {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("IP Address binding failed: {}", e);
            std::process::exit(1);
        }
    };

    dbg!("Active");

    axum::serve(listener, app).await.unwrap();
}