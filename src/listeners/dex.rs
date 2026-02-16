use ethers::prelude::*;
use ethers::types::{I256, U256};
use std::sync::Arc;
use anyhow::Result;
use tokio::sync::mpsc;
use crate::messages::DexEventMessage;

/// Pool price information
struct PriceInfo {
    price: f64,
    tick: i32,
    sqrt_price_x96: U256,
}

/// DEX event listener for UniswapV3 pools
pub struct DexListener {
    pub pool_address: Address,
    pub token0_symbol: String,
    pub token1_symbol: String,
    pub token0_decimals: u8,
    pub token1_decimals: u8,
    rpc_url: String,
    tx: mpsc::Sender<DexEventMessage>,
}

impl DexListener {
    /// Create a new DEX listener
    pub fn new(
        pool_address: String, 
        token0_symbol: String, 
        token1_symbol: String,
        token0_decimals: u8,
        token1_decimals: u8,
        rpc_url: String,
        tx: mpsc::Sender<DexEventMessage>,
    ) -> Self {
        let address = pool_address.parse().expect("Invalid pool address");
        Self {
            pool_address: address,
            token0_symbol,
            token1_symbol,
            token0_decimals,
            token1_decimals,
            rpc_url,
            tx,
        }
    }
    
    /// Start listening to pool events
    pub async fn start(&self) -> Result<()> {
        println!("[DexListener] Connecting to {}...", self.rpc_url);
        
        let provider = Provider::<Ws>::connect(&self.rpc_url).await?;
        let provider = Arc::new(provider);
        
        println!("[DexListener] ✓ Connected to Ethereum node");
        println!("[DexListener] ✓ Monitoring pool: {}", self.pool_address);
        println!("[DexListener] ✓ Pair: {}/{}", self.token0_symbol, self.token1_symbol);
        
        // Send initialization message
        self.send_initialization(&provider).await?;
        
        // Create filter for Swap events
        // UniswapV3 Swap event signature: Swap(address,address,int256,int256,uint160,uint128,int24)
        let swap_filter = Filter::new()
            .address(self.pool_address)
            .event("Swap(address,address,int256,int256,uint160,uint128,int24)");
        
        // Subscribe to events
        let mut stream = provider.subscribe_logs(&swap_filter).await?;
        
        println!("\n[DexListener] ✓ Subscribed to pool events");
        println!("[DexListener] Listening for swaps...\n");
        
        // Listen for events
        while let Some(log) = stream.next().await {
            self.handle_swap_event(log).await;
        }
        
        Ok(())
    }
    
    async fn send_initialization(&self, provider: &Arc<Provider<Ws>>) -> Result<()> {
        println!("\n[DexListener] === INITIALIZATION MESSAGE ===");
        
        // Get current block number
        if let Ok(block_number) = provider.get_block_number().await {
            println!("[DexListener] Current Block: {}", block_number);
        }
        
        println!("[DexListener] Pool Address: {}", self.pool_address);
        println!("[DexListener] Token0: {}", self.token0_symbol);
        println!("[DexListener] Token1: {}", self.token1_symbol);
        
        // Query current pool price from slot0
        if let Ok(price_info) = self.query_pool_price(provider).await {
            println!("[DexListener] Current Price: {} {}/{}", 
                price_info.price, 
                self.token1_symbol, 
                self.token0_symbol
            );
            println!("[DexListener] Tick: {}", price_info.tick);
            
            // Send message to strategy
            let msg = DexEventMessage::PriceUpdate {
                price: price_info.price,
                tick: price_info.tick,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            };
            let _ = self.tx.send(msg).await;
        } else {
            println!("[DexListener] Could not fetch current price");
        }
        
        println!("[DexListener] Status: Active & Monitoring");
        println!("[DexListener] ==============================\n");
        
        Ok(())
    }
    
    /// Query current pool price from slot0
    async fn query_pool_price(&self, provider: &Arc<Provider<Ws>>) -> Result<PriceInfo> {
        // UniswapV3 Pool slot0() function selector: 0x3850c7bd
        let slot0_selector = "3850c7bd";
        let data = format!("0x{}", slot0_selector);
        
        let tx = ethers::types::transaction::eip2718::TypedTransaction::Legacy(
            ethers::types::TransactionRequest {
                to: Some(self.pool_address.into()),
                data: Some(data.parse()?),
                ..Default::default()
            }
        );
        
        let result = provider.call(&tx, None).await?;
        
        // Parse slot0 return data:
        // uint160 sqrtPriceX96
        // int24 tick
        // uint16 observationIndex
        // uint16 observationCardinality
        // uint16 observationCardinalityNext
        // uint8 feeProtocol
        // bool unlocked
        
        if result.len() >= 64 {
            // Extract sqrtPriceX96 (first 32 bytes, but it's a uint160, so we take the last 20 bytes)
            let sqrt_price_x96_bytes = &result[12..32]; // Skip first 12 bytes to get uint160
            let sqrt_price_x96 = U256::from_big_endian(sqrt_price_x96_bytes);
            
            // Extract tick (next 32 bytes, but it's int24)
            let tick_bytes = &result[32..64];
            let tick = I256::from_raw(U256::from_big_endian(tick_bytes));
            
            // Convert sqrtPriceX96 to actual price
            // price = (sqrtPriceX96 / 2^96)^2
            let q96 = U256::from(1u128 << 96);
            let price = self.calculate_price_from_sqrt(sqrt_price_x96, q96);
            
            Ok(PriceInfo {
                price,
                tick: tick.as_i32(),
                sqrt_price_x96,
            })
        } else {
            Err(anyhow::anyhow!("Invalid slot0 response"))
        }
    }
    
    /// Calculate human-readable price from sqrtPriceX96
    fn calculate_price_from_sqrt(&self, sqrt_price_x96: U256, q96: U256) -> f64 {
        // price = (sqrtPriceX96 / 2^96)^2 * 10^(decimals0 - decimals1)
        // This gives us token1/token0 price
        
        let sqrt_price = sqrt_price_x96.as_u128() as f64;
        let divisor = q96.as_u128() as f64;
        let ratio = sqrt_price / divisor;
        let raw_price = ratio * ratio;
        
        // Adjust for decimals
        // If token0 has 18 decimals and token1 has 6 decimals:
        // We need to multiply by 10^(18-6) = 10^12
        let decimal_adjustment = 10f64.powi(self.token0_decimals as i32 - self.token1_decimals as i32);
        
        raw_price * decimal_adjustment
    }
    
    async fn handle_swap_event(&self, log: Log) {
        println!("\n[DexListener] === SWAP EVENT DETECTED ===");
        
        if let Some(block_number) = log.block_number {
            println!("[DexListener] Block: {}", block_number);
        }
        
        if let Some(tx_hash) = log.transaction_hash {
            println!("[DexListener] Tx Hash: {:?}", tx_hash);
        }
        
        // Parse swap data from topics and data
        // Topic 0: Event signature
        // Topic 1: sender (indexed)
        // Topic 2: recipient (indexed)
        // Data: amount0, amount1, sqrtPriceX96, liquidity, tick
        
        if log.topics.len() >= 3 {
            println!("[DexListener] Sender: {:?}", log.topics[1]);
            println!("[DexListener] Recipient: {:?}", log.topics[2]);
        }
        
        // Decode amounts from data field
        if log.data.len() >= 32 {
            println!("[DexListener] Raw Data Length: {} bytes", log.data.len());
            println!("[DexListener] Direction: {} ↔ {}", self.token0_symbol, self.token1_symbol);
        }
        
        println!("[DexListener] ===========================\n");
    }
}
