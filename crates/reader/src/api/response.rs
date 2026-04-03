use alloy::primitives::{Bytes, U256};
use alloy::rpc::{
    json_rpc::Id,
    types::{Block as AlloyBlock, Transaction as AlloyTransaction},
};
use anyhow::Result;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response as AxumResponse},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, to_value};

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
pub enum MethodResponse {
    EthGetTransactionByHash(Option<AlloyTransaction>),
    EthGetBlockByNumber(Option<AlloyBlock>),
    EthGetCode(Bytes),
    EthGetBalance(U256),
    EthChainId(u64),
    Other(Value),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    pub jsonrpc: String,
    pub id: Id,
    #[serde(flatten)]
    pub ret: Return,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Return {
    #[serde(rename = "error")]
    Error(String),
    #[serde(rename = "result")]
    Value(Value),
}

pub fn generate_response<T: Serialize>(jsonrpc: String, id: Id, result: Result<T>) -> AxumResponse {
    let (code, ret) = match result {
        Ok(value) => (StatusCode::OK, Return::Value(to_value(value).unwrap())),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Return::Error(error.to_string()),
        ),
    };
    let response = Response { jsonrpc, id, ret };
    (code, Json(response)).into_response()
}
