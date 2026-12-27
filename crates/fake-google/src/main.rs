use std::env;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:4813".to_owned());
    let listener = TcpListener::bind(address).await?;
    axum::serve(listener, fake_google::router()).await
}
