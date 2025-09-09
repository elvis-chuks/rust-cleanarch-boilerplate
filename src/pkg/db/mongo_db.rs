use std::sync::Arc;
use anyhow::Result;
use mongodb::{Client, Database};

// use crate::user::UserDb;

use crate::config::config::Config;

#[derive(Clone)]
pub struct Db {
    // pub user_db: UserDb,
}

impl Db {
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        let client = Client::with_uri_str(config.database_url.as_ref().unwrap()).await?;
        let db = client.database(&config.database_name.as_ref().unwrap());

        Ok(Db {
            // user_db: UserDb::new(db.clone()),
        })
    }
}
