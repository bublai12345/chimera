use anyhow::Result;
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExecutionNodeConfig {
    pub http: String,
    pub ws: String,
}

pub async fn read_config(env: &str) -> Result<ConfigJson> {
    let config_file = std::env::var(env).unwrap_or("./config.json".into());
    let config_json = tokio::fs::read_to_string(config_file).await?;
    let config_json: ConfigJson = serde_json::from_str(&config_json)?;
    Ok(config_json)
}
