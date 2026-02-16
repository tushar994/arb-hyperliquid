use serde::{Deserialize, Serialize};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use futures_util::{StreamExt, SinkExt};
use anyhow::Result;
use tokio::sync::mpsc;
use crate::messages::OrderbookMessage;

/// Hyperliquid orderbook listener
pub struct HyperliquidListener {
    pub coin: String,
    ws_url: String,
    tx: mpsc::Sender<OrderbookMessage>,
}

/// Orderbook update message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderbookUpdate {
    pub coin: String,
    pub timestamp: u64,
    pub bids: Vec<PriceLevel>,
    pub asks: Vec<PriceLevel>,
    pub is_snapshot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: f64,
    pub size: f64,
}

impl HyperliquidListener {
    /// Create a new Hyperliquid listener
    pub fn new(coin: String, tx: mpsc::Sender<OrderbookMessage>) -> Self {
        Self {
            coin,
            ws_url: "wss://api.hyperliquid.xyz/ws".to_string(),
            tx,
        }
    }
    
    /// Start listening to orderbook updates
    pub async fn start(&self) -> Result<()> {
        println!("[HyperliquidListener] Connecting to {}...", self.ws_url);
        
        let (ws_stream, _) = connect_async(&self.ws_url).await?;
        println!("[HyperliquidListener] ✓ Connected to Hyperliquid");
        
        let (mut write, mut read) = ws_stream.split();
        
        // Subscribe to orderbook updates
        let subscription = serde_json::json!({
            "method": "subscribe",
            "subscription": {
                "type": "l2Book",
                "coin": self.coin
            }
        });
        
        let sub_msg = Message::Text(subscription.to_string());
        write.send(sub_msg).await?;
        println!("[HyperliquidListener] ✓ Subscribed to {} orderbook", self.coin);
        
        // Send initial state message
        println!("\n[HyperliquidListener] === INITIALIZATION MESSAGE ===");
        println!("[HyperliquidListener] Coin: {}", self.coin);
        println!("[HyperliquidListener] Waiting for orderbook snapshot...\n");
        
        // Listen for updates
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    self.handle_message(&text).await;
                }
                Ok(Message::Close(_)) => {
                    println!("[HyperliquidListener] Connection closed");
                    break;
                }
                Err(e) => {
                    eprintln!("[HyperliquidListener] Error: {}", e);
                    break;
                }
                _ => {}
            }
        }
        
        Ok(())
    }
    
    async fn handle_message(&self, text: &str) {
        // Try to parse as orderbook update
        if let Ok(data) = serde_json::from_str::<serde_json::Value>(text) {
            if data.get("channel") == Some(&serde_json::json!("l2Book")) {
                if let Some(book_data) = data.get("data") {
                    self.process_orderbook(book_data);
                }
            }
        }
    }
    
    fn process_orderbook(&self, data: &serde_json::Value) {
        println!("\n[HyperliquidListener] === ORDERBOOK UPDATE ===");
        println!("[HyperliquidListener] Coin: {}", self.coin);
        
        let mut bids = Vec::new();
        let mut asks = Vec::new();
        
        if let Some(levels) = data.get("levels") {
            if let Some(bids_array) = levels.get(0).and_then(|v| v.as_array()) {
                println!("[HyperliquidListener] Top 3 Bids:");
                for (i, bid) in bids_array.iter().take(3).enumerate() {
                    if let (Some(px), Some(sz)) = (
                        bid.get("px").and_then(|v| v.as_str()),
                        bid.get("sz").and_then(|v| v.as_str())
                    ) {
                        if let (Ok(price), Ok(size)) = (px.parse::<f64>(), sz.parse::<f64>()) {
                            println!("[HyperliquidListener]   {}: {} @ {}", i + 1, sz, px);
                            bids.push((price, size));
                        }
                    }
                }
            }
            
            if let Some(asks_array) = levels.get(1).and_then(|v| v.as_array()) {
                println!("[HyperliquidListener] Top 3 Asks:");
                for (i, ask) in asks_array.iter().take(3).enumerate() {
                    if let (Some(px), Some(sz)) = (
                        ask.get("px").and_then(|v| v.as_str()),
                        ask.get("sz").and_then(|v| v.as_str())
                    ) {
                        if let (Ok(price), Ok(size)) = (px.parse::<f64>(), sz.parse::<f64>()) {
                            println!("[HyperliquidListener]   {}: {} @ {}", i + 1, sz, px);
                            asks.push((price, size));
                        }
                    }
                }
            }
        }
        
        // Send message to strategy
        if !bids.is_empty() && !asks.is_empty() {
            let msg = OrderbookMessage {
                coin: self.coin.clone(),
                bids,
                asks,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            };
            
            let tx = self.tx.clone();
            tokio::spawn(async move {
                let _ = tx.send(msg).await;
            });
        }
        
        println!("[HyperliquidListener] =========================\n");
    }
}
