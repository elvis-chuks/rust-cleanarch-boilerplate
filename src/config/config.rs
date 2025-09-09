// src/config.rs
use serde::Deserialize;
use std::{env, path::PathBuf};
use tracing::Level;
use tracing_subscriber::{EnvFilter, fmt};

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub debug: bool,

    #[serde(default = "default_port")]
    pub port: String,

    #[serde(default = "default_version")]
    pub version: String,

    #[serde(default = "default_env")]
    pub environment: String,

    #[serde(default = "default_hostname")]
    pub host_name: String,

    pub database_url: Option<String>,
    pub database_name: Option<String>,
    // ... rest of your fields ...
    #[serde(default = "default_bani_deposit_charge")]
    pub bani_deposit_charge: f64,
}

fn default_port() -> String { "5001".to_string() }
fn default_version() -> String { "v0.0.1".to_string() }
fn default_env() -> String { "dev".to_string() }
fn default_hostname() -> String { "localhost".to_string() }
fn default_bani_deposit_charge() -> f64 { 0.5 }

impl Config {
    pub fn from_env() -> Self {
        // 1. Search for `.env` file
        let mut dir = env::current_dir().expect("could not get current directory");
        loop {
            let env_path = dir.join(".env");
            if env_path.exists() {
                dotenvy::from_path(&env_path).expect("failed to load .env file");
                println!("Loaded .env from: {}", env_path.display());
                break;
            }
            let parent = dir.parent().map(PathBuf::from);
            match parent {
                Some(p) if p != dir => dir = p,
                _ => {
                    println!(".env file not found in any parent directories");
                    break;
                }
            }
        }

        // 2. Load env vars into struct
        let mut cfg = config::Config::builder()
            .add_source(config::Environment::default())
            .build()
            .unwrap();

        cfg.try_deserialize::<Config>()
            .expect("Failed to parse environment variables into Config")
    }

    pub fn init_logger(&self) {
        let level = if self.debug {
            Level::DEBUG
        } else {
            Level::INFO
        };

        // Structured JSON logging in prod, pretty in dev
        if self.environment == "prod" {
            tracing_subscriber::fmt()
                .with_env_filter(EnvFilter::from_default_env().add_directive(level.into()))
                .json()
                .init();
        } else {
            tracing_subscriber::fmt()
                .with_env_filter(EnvFilter::from_default_env().add_directive(level.into()))
                .pretty()
                .init();
        }

        tracing::info!("Logger initialized at {:?} level", level);
    }
}
