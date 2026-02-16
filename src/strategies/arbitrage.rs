use tokio::sync::mpsc;
use crate::messages::{OrderbookMessage, DexEventMessage, ExecutionCommand, ExecutionAction};
use crate::metrics::{
    PRICE_DIFF_BPS, HL_BID_PRICE, HL_ASK_PRICE, DEX_PRICE, 
    ARB_OPPORTUNITIES, EXECUTION_COMMANDS, EXPECTED_PROFIT_BPS,
    SPREAD_BUY_HL_SELL_DEX, SPREAD_BUY_DEX_SELL_HL
};

/// Arbitrage strategy that receives data from listeners and sends commands to executor
pub struct ArbitrageStrategy {
    pub name: String,
    min_profit_bps: f64,
    order_size_usd: f64,
    
    // Latest data
    latest_hl_bid: Option<f64>,
    latest_hl_ask: Option<f64>,
    latest_dex_price: Option<f64>,
}

impl ArbitrageStrategy {
    pub fn new(name: String, min_profit_bps: f64, order_size_usd: f64) -> Self {
        Self {
            name,
            min_profit_bps,
            order_size_usd,
            latest_hl_bid: None,
            latest_hl_ask: None,
            latest_dex_price: None,
        }
    }
    
    /// Run the strategy, receiving from listeners and sending to executor
    pub async fn run(
        mut self,
        mut orderbook_rx: mpsc::Receiver<OrderbookMessage>,
        mut dex_rx: mpsc::Receiver<DexEventMessage>,
        executor_tx: mpsc::Sender<ExecutionCommand>,
    ) {
        println!("[Strategy:{}] Starting...", self.name);
        
        loop {
            tokio::select! {
                Some(orderbook) = orderbook_rx.recv() => {
                    self.handle_orderbook(orderbook, &executor_tx).await;
                }
                Some(dex_event) = dex_rx.recv() => {
                    self.handle_dex_event(dex_event, &executor_tx).await;
                }
                else => {
                    println!("[Strategy:{}] All channels closed, shutting down", self.name);
                    break;
                }
            }
        }
    }
    
    async fn handle_orderbook(&mut self, orderbook: OrderbookMessage, executor_tx: &mpsc::Sender<ExecutionCommand>) {
        println!("\n[Strategy:{}] === Received Orderbook ===", self.name);
        
        if let (Some((bid_price, _)), Some((ask_price, _))) = (orderbook.best_bid(), orderbook.best_ask()) {
            println!("[Strategy:{}] HL Bid: ${:.4}, Ask: ${:.4}, Spread: {:.4} bps", 
                self.name, bid_price, ask_price, 
                ((ask_price - bid_price) / bid_price) * 10000.0);
            
            self.latest_hl_bid = Some(bid_price);
            self.latest_hl_ask = Some(ask_price);
            
            // Record bid/ask metrics
            HL_BID_PRICE.set(bid_price);
            HL_ASK_PRICE.set(ask_price);
            
            // For backward compatibility, also record mid price
            let mid_price = (bid_price + ask_price) / 2.0;
            
            // Check for arbitrage opportunity
            self.check_arbitrage(executor_tx).await;
        }
    }
    
    async fn handle_dex_event(&mut self, event: DexEventMessage, executor_tx: &mpsc::Sender<ExecutionCommand>) {
        match event {
            DexEventMessage::PriceUpdate { price, tick, .. } => {
                println!("\n[Strategy:{}] === Received DEX Price ===", self.name);
                println!("[Strategy:{}] DEX Price: ${:.4} (tick: {})", self.name, price, tick);
                
                self.latest_dex_price = Some(price);
                
                // Record metric
                DEX_PRICE.set(price);
                
                // Check for arbitrage opportunity
                self.check_arbitrage(executor_tx).await;
            }
            DexEventMessage::Swap { block_number, .. } => {
                println!("[Strategy:{}] DEX Swap detected at block {}", self.name, block_number);
            }
        }
    }
    
    async fn check_arbitrage(&self, executor_tx: &mpsc::Sender<ExecutionCommand>) {
        if let (Some(hl_bid), Some(hl_ask), Some(dex_price)) = 
            (self.latest_hl_bid, self.latest_hl_ask, self.latest_dex_price) {
            
            // Calculate directional spreads (more realistic for arbitrage)
            
            // Scenario 1: Buy on HL (pay ask), Sell on DEX
            // Profit = dex_price - hl_ask
            let spread_buy_hl = ((dex_price - hl_ask) / hl_ask) * 10000.0;
            SPREAD_BUY_HL_SELL_DEX.set(spread_buy_hl);
            
            // Scenario 2: Buy on DEX, Sell on HL (receive bid)
            // Profit = hl_bid - dex_price
            let spread_buy_dex = ((hl_bid - dex_price) / dex_price) * 10000.0;
            SPREAD_BUY_DEX_SELL_HL.set(spread_buy_dex);
            
            // Legacy mid-price difference (for backward compatibility)
            let mid_price = (hl_bid + hl_ask) / 2.0;
            let mid_diff_bps = ((dex_price - mid_price).abs() / mid_price) * 10000.0;
            PRICE_DIFF_BPS.set(mid_diff_bps);
            
            println!("[Strategy:{}] Spreads:", self.name);
            println!("[Strategy:{}]   Buy HL @ ${:.4}, Sell DEX @ ${:.4}: {:.2} bps", 
                self.name, hl_ask, dex_price, spread_buy_hl);
            println!("[Strategy:{}]   Buy DEX @ ${:.4}, Sell HL @ ${:.4}: {:.2} bps", 
                self.name, dex_price, hl_bid, spread_buy_dex);
            
            // Pick the best direction
            let (best_spread, best_direction) = if spread_buy_hl > spread_buy_dex {
                (spread_buy_hl, "buy_hl_sell_dex")
            } else {
                (spread_buy_dex, "buy_dex_sell_hl")
            };
            
            println!("[Strategy:{}] Best spread: {:.2} bps ({}) (min: {:.2} bps)", 
                self.name, best_spread, best_direction, self.min_profit_bps);
            
            if best_spread >= self.min_profit_bps {
                // Record opportunity metrics
                ARB_OPPORTUNITIES.inc();
                EXPECTED_PROFIT_BPS.observe(best_spread);
                
                // Create execution command for best direction
                let action = if spread_buy_hl > spread_buy_dex {
                    ExecutionAction::BuyHlSellDex {
                        amount_usd: self.order_size_usd,
                        hl_price: hl_ask,  // Pay ask to buy
                        dex_price,
                        expected_profit_bps: spread_buy_hl,
                    }
                } else {
                    ExecutionAction::BuyDexSellHl {
                        amount_usd: self.order_size_usd,
                        dex_price,
                        hl_price: hl_bid,  // Receive bid when selling
                        expected_profit_bps: spread_buy_dex,
                    }
                };
                
                let command = ExecutionCommand {
                    strategy_name: self.name.clone(),
                    action,
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                };
                
                println!("\n[Strategy:{}] 🚨 ARBITRAGE OPPORTUNITY DETECTED! 🚨", self.name);
                println!("[Strategy:{}] Sending execution command...", self.name);
                
                // Record execution command metric
                EXECUTION_COMMANDS.inc();
                
                let _ = executor_tx.send(command).await;
            }
        }
    }
}
