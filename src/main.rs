use std::sync::Arc;
use tracing::info;
use poly_api::pkg::app::app::App;
use poly_api::pkg::db::mongo_db::Db;
use poly_api::pkg::server::http::http_server::Server;

#[tokio::main]
async fn main() {
    let my_app = Arc::new(App::new().await.unwrap());

    let svr: Server = Server::new(my_app.clone()).unwrap();
    svr.run().await.expect("TODO: panic message");
}
