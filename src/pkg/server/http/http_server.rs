use std::net::SocketAddr;
use std::sync::Arc;
use axum::response::IntoResponse;
use axum::Router;
use tower_http::cors::CorsLayer;
use anyhow::Result;
use axum::http::{HeaderValue, Method};
use axum::http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use axum::routing::get;
use crate::pkg::app::app::App;

pub struct Server {
    app: Arc<App>,
    router: Router
}

impl Server {
    pub fn new(app: Arc<App>) -> Result<Self> {
        if app.config.port.is_empty() {
            anyhow::bail!("port cannot be empty, enter number from 1000-65000");
        }

        let cors = CorsLayer::new()
            .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
            .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
            .allow_credentials(true)
            .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

        // setup routes (handlers)
        let router = Router::new()
            .route("/health", get(Self::health_handler))
            .layer(cors);

        Ok(Self { app, router })
    }

    async fn health_handler() -> impl IntoResponse {
        axum::Json(serde_json::json!({
            "status": "ok",
            "msg": "server is healthy"
        }))
    }

    pub async fn run(self) -> Result<()> {
        let addr: SocketAddr = format!("0.0.0.0:{}", self.app.config.port).parse()?;
        tracing::info!("🚀 Started http server on port {}", self.app.config.port);

        axum::serve(
            tokio::net::TcpListener::bind(addr).await?,
            self.router.into_make_service(),
        )
            .with_graceful_shutdown(shutdown_signal())
            .await?;

        Ok(())
    }
}

async fn shutdown_signal() {
    use tokio::signal::unix::{signal, SignalKind};

    let mut sigint = signal(SignalKind::interrupt()).unwrap();
    let mut sigterm = signal(SignalKind::terminate()).unwrap();

    tokio::select! {
        _ = sigint.recv() => {},
        _ = sigterm.recv() => {},
    }

    tracing::info!("Shutting down server...");
}