use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct HyperliquidClient {
    client: Client,
    api_key: String,
    api_secret: String,
    base_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Balance {
    pub coin: String,
    pub total: f64,
    pub available: f64,
    pub hold: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderRequest {
    pub coin: String,
    pub is_buy: bool,
    pub sz: f64,
    pub limit_px: f64,
    pub order_type: OrderType,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OrderType {
    Market,
    Limit,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderResponse {
    pub status: String,
    pub response: OrderData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderData {
    #[serde(rename = "type")]
    pub order_type: String,
    pub data: OrderInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderInfo {
    pub statuses: Vec<OrderStatus>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderStatus {
    pub oid: u64,
    pub filled: FilledInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FilledInfo {
    pub total_sz: String,
    pub avg_px: String,
}

impl HyperliquidClient {
    pub fn new(api_key: String, api_secret: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            api_secret,
            base_url: "https://api.hyperliquid.xyz".to_string(),
        }
    }

    /// Get account balance for a specific coin
    pub async fn get_balance(&self, coin: &str) -> Result<Balance, Box<dyn std::error::Error>> {
        let endpoint = format!("{}/info", self.base_url);
        
        let payload = serde_json::json!({
            "type": "clearinghouseState",
            "user": self.api_key  // In real implementation, this would be the wallet address
        });

        let response = self.client
            .post(&endpoint)
            .json(&payload)
            .send()
            .await?;

        // Parse response and extract balance for specific coin
        let balances: serde_json::Value = response.json().await?;
        
        // This is a simplified version - real implementation would parse the actual response format
        let balance = Balance {
            coin: coin.to_string(),
            total: 1000.0,  // Placeholder
            available: 1000.0,
            hold: 0.0,
        };

        Ok(balance)
    }

    /// Place a market buy order
    pub async fn place_market_buy(
        &self,
        coin: &str,
        size: f64,
    ) -> Result<OrderResponse, Box<dyn std::error::Error>> {
        println!("[HyperliquidClient] Placing market BUY: {} {}", size, coin);
        
        let endpoint = format!("{}/exchange", self.base_url);
        
        let order = OrderRequest {
            coin: coin.to_string(),
            is_buy: true,
            sz: size,
            limit_px: 0.0,  // Market order
            order_type: OrderType::Market,
        };

        let payload = serde_json::json!({
            "type": "order",
            "orders": [order],
            "grouping": "na"
        });

        // In real implementation, would sign the request
        let response = self.client
            .post(&endpoint)
            .json(&payload)
            .send()
            .await?;

        let order_response: OrderResponse = response.json().await?;
        println!("[HyperliquidClient] Order placed: {:?}", order_response);
        
        Ok(order_response)
    }

    /// Place a market sell order
    pub async fn place_market_sell(
        &self,
        coin: &str,
        size: f64,
    ) -> Result<OrderResponse, Box<dyn std::error::Error>> {
        println!("[HyperliquidClient] Placing market SELL: {} {}", size, coin);
        
        let endpoint = format!("{}/exchange", self.base_url);
        
        let order = OrderRequest {
            coin: coin.to_string(),
            is_buy: false,
            sz: size,
            limit_px: 0.0,
            order_type: OrderType::Market,
        };

        let payload = serde_json::json!({
            "type": "order",
            "orders": [order],
            "grouping": "na"
        });

        let response = self.client
            .post(&endpoint)
            .json(&payload)
            .send()
            .await?;

        let order_response: OrderResponse = response.json().await?;
        println!("[HyperliquidClient] Order placed: {:?}", order_response);
        
        Ok(order_response)
    }

    /// Query order status
    pub async fn get_order_status(&self, order_id: u64) -> Result<OrderStatus, Box<dyn std::error::Error>> {
        let endpoint = format!("{}/info", self.base_url);
        
        let payload = serde_json::json!({
            "type": "orderStatus",
            "user": self.api_key,
            "oid": order_id
        });

        let response = self.client
            .post(&endpoint)
            .json(&payload)
            .send()
            .await?;

        let status: OrderStatus = response.json().await?;
        Ok(status)
    }

    /// Cancel an order
    pub async fn cancel_order(&self, order_id: u64) -> Result<(), Box<dyn std::error::Error>> {
        println!("[HyperliquidClient] Cancelling order: {}", order_id);
        
        let endpoint = format!("{}/exchange", self.base_url);
        
        let payload = serde_json::json!({
            "type": "cancel",
            "cancels": [{"oid": order_id}]
        });

        self.client
            .post(&endpoint)
            .json(&payload)
            .send()
            .await?;

        Ok(())
    }
}
