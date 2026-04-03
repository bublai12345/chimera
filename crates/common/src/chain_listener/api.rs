use anyhow::Result;

use alloy::{
    eips::BlockNumberOrTag,
    providers::{Provider, ProviderBuilder, RootProvider, WsConnect},
};

use crate::config::ExecutionNodeConfig;

pub async fn create_providers(
    execution_node: ExecutionNodeConfig,
) -> Result<(RootProvider, RootProvider)> {
    let http = RootProvider::new_http(
        execution_node
            .http
            .parse()
            .expect("invalid execution node url"),
    );

    let ws_connect = WsConnect::new(execution_node.ws);
    let ws = ProviderBuilder::new()
        .disable_recommended_fillers()
        .connect_ws(ws_connect)
        .await?;

    Ok((http, ws))
}

pub async fn get_block_number(provider: &RootProvider, block_id: BlockNumberOrTag) -> Result<u64> {
    let block = provider.get_block_by_number(block_id).await?;
    Ok(block.expect("No block returned by the node").header.number)
}
