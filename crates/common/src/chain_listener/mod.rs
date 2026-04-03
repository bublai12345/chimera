use std::sync::Arc;

use alloy::{
    eips::BlockNumberOrTag,
    providers::{Provider, RootProvider},
    rpc::types::eth::Header,
};
use anyhow::Result;
use futures::StreamExt;
use tokio::sync::RwLock;

mod api;

use crate::{chain_listener::api::get_block_number, config::ExecutionNodeConfig};

#[derive(Clone, Debug)]
pub struct ChainListener {
    inner: Arc<RwLock<ChainListenerInner>>,
}

impl ChainListener {
    pub async fn init(execution_node: ExecutionNodeConfig) -> Result<Self> {
        let (http, ws) = api::create_providers(execution_node).await?;
        let inner = Arc::new(RwLock::new(ChainListenerInner::init(&http).await?));
        let listener = Self { inner };

        let listener_clone = listener.clone();
        tokio::spawn(async move {
            let subscription = ws.subscribe_blocks().await.unwrap(); // TODO: handle the error properly - and why can't i just move it outside of the closure?
            let mut stream = subscription.into_stream();
            while let Some(header) = stream.next().await {
                // TODO: handle re-orgs here
                if let Err(e) = listener_clone.refresh(&header, &http).await {
                    tracing::error!("Can't refresh chain info: {}", e);
                    unimplemented!() // TODO: handle these errors
                }
            }
        });

        Ok(listener)
    }

    async fn refresh(&self, new_nead: &Header, provider: &RootProvider) -> Result<()> {
        let finalized = get_block_number(provider, BlockNumberOrTag::Finalized).await?;
        let safe = get_block_number(provider, BlockNumberOrTag::Safe).await?;
        let latest = new_nead.inner.number;
        self.inner.write().await.refresh(finalized, safe, latest);
        tracing::info!("chain info refreshed: {:?}", self);
        Ok(())
    }

    pub async fn latest(&self) -> i64 {
        self.inner.read().await.latest as i64
    }

    pub async fn safe(&self) -> i64 {
        self.inner.read().await.safe as i64
    }

    pub async fn finalized(&self) -> i64 {
        self.inner.read().await.finalized as i64
    }
}

// TODO: handle reorgs
#[derive(Debug)]
struct ChainListenerInner {
    safe: u64,
    finalized: u64,
    latest: u64,
}

impl ChainListenerInner {
    async fn init(provider: &RootProvider) -> Result<Self> {
        Ok(Self {
            finalized: get_block_number(provider, BlockNumberOrTag::Finalized).await?,
            safe: get_block_number(provider, BlockNumberOrTag::Safe).await?,
            latest: get_block_number(provider, BlockNumberOrTag::Latest).await?,
        })
    }

    fn refresh(&mut self, finalized: u64, safe: u64, latest: u64) {
        self.finalized = finalized;
        self.safe = safe;
        self.latest = latest;
    }
}
