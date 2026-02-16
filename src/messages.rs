use serde::{Deserialize, Serialize};

/// Message from Hyperliquid listener to strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderbookMessage {
    pub coin: String,
    pub bids: Vec<(f64, f64)>,  // (price, size)
    pub asks: Vec<(f64, f64)>,  // (price, size)
    pub timestamp: u64,
}

impl OrderbookMessage {
    pub fn best_bid(&self) -> Option<(f64, f64)> {
        self.bids.first().copied()
    }
    
    pub fn best_ask(&self) -> Option<(f64, f64)> {
        self.asks.first().copied()
    }
}

/// Message from DEX listener to strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DexEventMessage {
    /// Initial price from pool
    PriceUpdate {
        price: f64,
        tick: i32,
        timestamp: u64,
    },
    /// Swap event detected
    Swap {
        block_number: u64,
        tx_hash: String,
        timestamp: u64,
    },
}

/// Command from strategy to executor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionCommand {
    pub strategy_name: String,
    pub action: ExecutionAction,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExecutionAction {
    /// Buy on DEX, sell on Hyperliquid
    BuyDexSellHl {
        amount_usd: f64,
        dex_price: f64,
        hl_price: f64,
        expected_profit_bps: f64,
    },
    /// Buy on Hyperliquid, sell on DEX
    BuyHlSellDex {
        amount_usd: f64,
        hl_price: f64,
        dex_price: f64,
        expected_profit_bps: f64,
    },
}
