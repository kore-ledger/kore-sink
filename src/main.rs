use axum::http::{header, Method};
use enviroment::{build_address_http, mongodb_url};
use middleware::tower_trace;
use mongo::MongoDB;
use server::build_routes;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;
use tracing_subscriber::EnvFilter;

mod middleware;
mod server;
mod enviroment;
mod error;
mod mongo;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init()
        .unwrap();

    let addr = build_address_http();
    info!("Listening on: {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    let url = mongodb_url();
    info!("Connecting to MongoDB: {}", url);
    let mongodb = MongoDB::new(&url).await.expect("Can not init MongoDB");

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE])
        .allow_origin(Any);

    info!("Building routes");
    axum::serve(
        listener,
        tower_trace(build_routes(mongodb))
            .layer(cors)
            .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
