use alloy::{
    eips::BlockNumberOrTag,
    primitives::{Address, B256, BlockHash, Bytes, U256},
    rpc::{
        json_rpc::Id,
        types::{Filter, TransactionRequest},
    },
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub jsonrpc: String,
    pub id: Id,
    #[serde(flatten)]
    pub method: Method,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "method", content = "params")]
pub enum Method {
    #[serde(rename = "web3_clientVersion")]
    Web3ClientVersion(),

    #[serde(rename = "web3_sha3")]
    Web3Sha3([Bytes; 1]),

    #[serde(rename = "net_version")]
    NetVersion(),

    #[serde(rename = "net_listening")]
    NetListening(),

    #[serde(rename = "net_peerCount")]
    NetPeerCount(),

    #[serde(rename = "personal_sign")]
    PersonalSign(Bytes, B256),

    #[serde(rename = "eth_protocolVersion")]
    EthProtocolVersion(),

    #[serde(rename = "eth_networkId")]
    EthNetworkId(),

    #[serde(rename = "eth_syncing")]
    EthSyncing(),

    #[serde(rename = "eth_coinbase")]
    EthCoinbase(),

    #[serde(rename = "eth_mining")]
    EthMining(),

    #[serde(rename = "eth_hashrate")]
    EthHashrate(),

    #[serde(rename = "eth_gasPrice")]
    EthGasPrice(),

    #[serde(rename = "eth_accounts")]
    EthAccounts(),

    #[serde(rename = "eth_chainId")]
    EthChainId(),

    #[serde(rename = "eth_blockNumber")]
    EthBlockNumber(),

    #[serde(rename = "eth_getBalance")]
    EthGetBalance(Address, BlockNumberOrTag),

    #[serde(rename = "eth_getStorageAt")]
    EthGetStorageAt(Address, U256, BlockNumberOrTag),

    #[serde(rename = "eth_getTransactionCount")]
    EthGetTransactionCount(Address, BlockNumberOrTag),

    #[serde(rename = "eth_getBlockTransactionCountByHash")]
    EthGetBlockTransactionCountByHash([BlockHash; 1]),

    #[serde(rename = "eth_getBlockTransactionCountByNumber")]
    EthGetBlockTransactionCountByNumber([BlockNumberOrTag; 1]),

    #[serde(rename = "eth_getUncleCountByBlockHash")]
    EthGetUncleCountByBlockHash([BlockHash; 1]),

    #[serde(rename = "eth_getUncleCountByBlockNumber")]
    EthGetUncleCountByBlockNumber([BlockNumberOrTag; 1]),

    #[serde(rename = "eth_getCode")]
    EthGetCode(Address, BlockNumberOrTag),

    #[serde(rename = "eth_sign")]
    EthSign(Address, Bytes),

    #[serde(rename = "eth_call")]
    EthCall(
        TransactionRequest,
        #[serde(default)] Option<BlockNumberOrTag>,
        #[serde(default)] Option<StateOverrideSet>,
    ),

    #[serde(rename = "eth_estimateGas")]
    EthEstimateGas(
        TransactionRequest,
        #[serde(default)] Option<BlockNumberOrTag>,
        #[serde(default)] Option<StateOverrideSet>,
    ),

    #[serde(rename = "eth_getBlockByHash")]
    EthGetBlockByHash(BlockHash, bool),

    #[serde(rename = "eth_getBlockByNumber")]
    EthGetBlockByNumber(BlockNumberOrTag, bool),

    #[serde(rename = "eth_getTransactionByHash")]
    EthGetTransactionByHash([BlockHash; 1]),

    #[serde(rename = "eth_getTransactionByBlockHashAndIndex")]
    EthGetTransactionByBlockHashAndIndex(BlockHash, U256),

    #[serde(rename = "eth_getTransactionByBlockNumberAndIndex")]
    EthGetTransactionByBlockNumberAndIndex(BlockNumberOrTag, U256),

    #[serde(rename = "eth_getTransactionReceipt")]
    EthGetTransactionReceipt([BlockHash; 1]),

    #[serde(rename = "eth_getUncleByBlockHashAndIndex")]
    EthGetUncleByBlockHashAndIndex(BlockHash, U256),

    #[serde(rename = "eth_getUncleByBlockNumberAndIndex")]
    EthGetUncleByBlockNumberAndIndex(BlockNumberOrTag, U256),

    #[serde(rename = "eth_getCompilers")]
    EthGetCompilers(),

    #[serde(rename = "eth_getFilterChanges")]
    EthGetFilterChanges(U256),

    #[serde(rename = "eth_getFilterLogs")]
    EthGetFilterLogs(U256),

    #[serde(rename = "eth_getLogs")]
    EthGetLogs([Filter; 1]),

    #[serde(rename = "eth_getWork")]
    EthGetWork(),

    // #[serde(rename = "eth_feeHistory")]
    // EthFeeHistory(Number, BlockNumberOrTag, #[serde(default)] Vec<f64>),

    // #[serde(rename = "debug_traceTransaction")]
    // DebugTraceTransaction(BlockHash, #[serde(default)] DebugTracingOptions),

    // #[serde(rename = "debug_traceCall")]
    // DebugTraceCall(
    //     TransactionRequest,
    //     #[serde(default)] Option<BlockNumberOrTag>,
    //     #[serde(default)] DebugTracingCallOptions,
    // ),
    #[serde(rename = "txpool_content")]
    TxPoolContent(),

    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StateOverrideSet {} // not supported yet
