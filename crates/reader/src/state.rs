use std::{collections::HashMap, sync::Arc};

use anyhow::Result;
use chimera_common::chain_listener::ChainListener;
use chimera_db::StorageManager;
use reqwest::Client;

use chimera_common::config::ConfigJson;

#[derive(Clone)]
pub struct ReaderState {
    pub client: Client,
    pub bypass_all: bool,
    pub chain_name: Arc<HashMap<String, u64>>,
    pub chain: Arc<HashMap<u64, Chain>>,
}

pub struct Chain {
    pub bypass: bool,
    pub rpc_url: String,
    pub storage: StorageManager,
    pub listener: ChainListener,
}

impl ReaderState {
    pub async fn from_config(config: ConfigJson) -> Result<Self> {
        let client = Client::new();
        let bypass_all = config.bypass_all;
        let mut chain_name = HashMap::with_capacity(config.chains.len());
        let mut chain = HashMap::with_capacity(config.chains.len());

        for chain_config in config.chains {
            let storage = StorageManager::new(&chain_config.db_url).await?;
            let c = Chain {
                bypass: chain_config.bypass,
                rpc_url: chain_config.execution_node.http.clone(),
                storage,
                listener: ChainListener::init(chain_config.execution_node).await?,
            };
            chain_name.insert(chain_config.chain_name, chain_config.chain_id);
            chain.insert(chain_config.chain_id, c);
        }

        let chain_name = Arc::new(chain_name);
        let chain = Arc::new(chain);

        Ok(Self {
            client,
            bypass_all,
            chain_name,
            chain,
        })
    }
}
