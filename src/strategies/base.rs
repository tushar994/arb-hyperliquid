use std::collections::HashMap;
use std::error::Error;

/// Trait defining the interface for trading strategies
pub trait Strategy {
    /// Receive data from listeners
    fn receive_data(&mut self, data: MarketDataInput) -> Result<(), Box<dyn Error>>;
    
    /// Build or update the order book
    fn build_orderbook(&mut self) -> Result<(), Box<dyn Error>>;
    
    /// Analyze market conditions
    fn analyze(&self) -> Result<AnalysisResult, Box<dyn Error>>;
    
    /// Decide whether to execute trades and return execution instructions
    fn decide_execution(&self) -> Result<Option<ExecutionDecision>, Box<dyn Error>>;
}

/// Input data from listeners
#[derive(Debug, Clone)]
pub struct MarketDataInput {
    pub exchange: String,
    pub symbol: String,
    pub timestamp: u64,
    pub bids: Vec<OrderLevel>,
    pub asks: Vec<OrderLevel>,
}

/// Represents a price level in the order book
#[derive(Debug, Clone)]
pub struct OrderLevel {
    pub price: f64,
    pub quantity: f64,
}

/// Result of market analysis
#[derive(Debug)]
pub struct AnalysisResult {
    pub best_bid: Option<f64>,
    pub best_ask: Option<f64>,
    pub spread: Option<f64>,
    pub opportunity_detected: bool,
}

/// Decision to execute trades
#[derive(Debug, Clone)]
pub struct ExecutionDecision {
    pub should_execute: bool,
    pub transactions: Vec<Transaction>,
    pub reason: String,
}

/// Represents a transaction to be executed
#[derive(Debug, Clone)]
pub struct Transaction {
    pub exchange: String,
    pub symbol: String,
    pub side: Side,
    pub quantity: f64,
    pub price: Option<f64>, // None for market orders
}

#[derive(Debug, Clone)]
pub enum Side {
    Buy,
    Sell,
}

/// Base implementation of a Strategy
pub struct BaseStrategy {
    pub name: String,
    pub orderbooks: HashMap<String, OrderBook>,
    pub min_profit_threshold: f64,
}

/// Order book structure
#[derive(Debug, Clone)]
pub struct OrderBook {
    pub symbol: String,
    pub exchange: String,
    pub bids: Vec<OrderLevel>,
    pub asks: Vec<OrderLevel>,
    pub last_update: u64,
}

impl BaseStrategy {
    /// Create a new BaseStrategy instance
    pub fn new(name: String, min_profit_threshold: f64) -> Self {
        Self {
            name,
            orderbooks: HashMap::new(),
            min_profit_threshold,
        }
    }
    
    /// Get the best bid from an order book
    fn get_best_bid(&self, key: &str) -> Option<f64> {
        self.orderbooks
            .get(key)
            .and_then(|ob| ob.bids.first())
            .map(|level| level.price)
    }
    
    /// Get the best ask from an order book
    fn get_best_ask(&self, key: &str) -> Option<f64> {
        self.orderbooks
            .get(key)
            .and_then(|ob| ob.asks.first())
            .map(|level| level.price)
    }
}

impl Strategy for BaseStrategy {
    fn receive_data(&mut self, data: MarketDataInput) -> Result<(), Box<dyn Error>> {
        let key = format!("{}:{}", data.exchange, data.symbol);
        
        let orderbook = OrderBook {
            symbol: data.symbol.clone(),
            exchange: data.exchange.clone(),
            bids: data.bids,
            asks: data.asks,
            last_update: data.timestamp,
        };
        
        self.orderbooks.insert(key, orderbook);
        println!("[{}] Received data for {}", self.name, data.symbol);
        Ok(())
    }
    
    fn build_orderbook(&mut self) -> Result<(), Box<dyn Error>> {
        println!("[{}] Building order books... ({} books)", self.name, self.orderbooks.len());
        Ok(())
    }
    
    fn analyze(&self) -> Result<AnalysisResult, Box<dyn Error>> {
        // Simple analysis: check if we have any order books
        let best_bid = self.orderbooks.values()
            .filter_map(|ob| ob.bids.first())
            .map(|level| level.price)
            .max_by(|a, b| a.partial_cmp(b).unwrap());
            
        let best_ask = self.orderbooks.values()
            .filter_map(|ob| ob.asks.first())
            .map(|level| level.price)
            .min_by(|a, b| a.partial_cmp(b).unwrap());
        
        let spread = match (best_bid, best_ask) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        };
        
        let opportunity_detected = spread.map_or(false, |s| s > self.min_profit_threshold);
        
        Ok(AnalysisResult {
            best_bid,
            best_ask,
            spread,
            opportunity_detected,
        })
    }
    
    fn decide_execution(&self) -> Result<Option<ExecutionDecision>, Box<dyn Error>> {
        let analysis = self.analyze()?;
        
        if analysis.opportunity_detected {
            println!("[{}] Opportunity detected! Spread: {:?}", self.name, analysis.spread);
            Ok(Some(ExecutionDecision {
                should_execute: true,
                transactions: vec![],
                reason: "Profitable arbitrage opportunity detected".to_string(),
            }))
        } else {
            Ok(None)
        }
    }
}
