use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};

use chimera_common::config::ExecutionNodeConfig;

/// Reader configuration
#[derive(Parser, Debug, Clone)]
pub struct Config {
    /// RPC URL endpoint for Ethereum node
    #[clap(
        env = "CHIMERA_READER_CONFIG_FILE",
        long = "config",
        default_value = "./config.json"
    )]
    pub config_file: PathBuf,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigJson {
    pub bypass_all: bool,
    pub chains: Vec<ChainConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChainConfig {
    pub bypass: bool,
    pub chain_id: u64,
    pub chain_name: String,
    pub db_url: Vec<String>,
    pub execution_node: ExecutionNodeConfig,
}

pub async fn read_config(config: Config) -> Result<ConfigJson> {
    let config_file = config.config_file;
    let config_json = tokio::fs::read_to_string(config_file).await?;
    let config_json: ConfigJson = serde_json::from_str(&config_json)?;
    Ok(config_json)
}
