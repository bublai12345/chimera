#![cfg(test)]

use alloy::providers::Provider;
use anyhow::Result;

pub mod provider;

use provider::create_provider;

#[tokio::test]
async fn smoke_test() -> Result<()> {
    let provider = create_provider();

    let block = provider
        .get_block_by_number(0.into())
        .await
        .expect("Failed to get block by number");
    eprintln!("block = {:?}", block);

    Ok(())
}
