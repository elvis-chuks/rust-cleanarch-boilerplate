// src/app.rs
use std::sync::Arc;
use anyhow::Result;

use crate::config::config::Config;
use crate::pkg::db::mongo_db::Db;

pub struct App {
    pub config: Arc<Config>,
    pub db: Option<Arc<Db>>,

    // pub user_service: Arc<dyn UserService>,
}

impl App {
    pub async fn new() -> Result<App> {
        // 1. Load config
        let config = Arc::new(Config::from_env());
        config.init_logger();

        // 2. Init DB

        let repo: Db = Db::new(config.clone()).await?;
        let db = Option::from(Arc::from(repo));

        // 3. Register services
        // let otp_service = Arc::new(OtpServiceImpl::new(db.clone(), config.clone()));

        Ok(App {
            config,
            db,
        })
    }
}
