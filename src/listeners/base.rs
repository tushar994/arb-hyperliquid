use std::error::Error;

/// Trait defining the interface for exchange data listeners
pub trait Listener {
    /// Establish connection to the exchange
    fn connect(&mut self) -> Result<(), Box<dyn Error>>;
    
    /// Start listening for data from the exchange
    fn listen(&mut self) -> Result<(), Box<dyn Error>>;
    
    /// Process incoming message and interpret the data
    fn process_message(&self, raw_data: &str) -> Result<MarketData, Box<dyn Error>>;
    
    /// Send processed data to the strategy
    fn send_to_strategy(&self, data: MarketData) -> Result<(), Box<dyn Error>>;
    
    /// Disconnect from the exchange
    fn disconnect(&mut self) -> Result<(), Box<dyn Error>>;
}

/// Represents processed market data from the exchange
#[derive(Debug, Clone)]
pub struct MarketData {
    pub symbol: String,
    pub timestamp: u64,
    pub data_type: DataType,
    pub raw_payload: String,
}

/// Types of market data that can be received
#[derive(Debug, Clone)]
pub enum DataType {
    OrderBook,
    Trade,
    Ticker,
    Other(String),
}

/// Base implementation of a Listener
pub struct BaseListener {
    pub exchange_name: String,
    pub is_connected: bool,
    pub subscribed_symbols: Vec<String>,
}

impl BaseListener {
    /// Create a new BaseListener instance
    pub fn new(exchange_name: String) -> Self {
        Self {
            exchange_name,
            is_connected: false,
            subscribed_symbols: Vec::new(),
        }
    }
    
    /// Subscribe to a symbol
    pub fn subscribe(&mut self, symbol: String) {
        self.subscribed_symbols.push(symbol);
    }
}

impl Listener for BaseListener {
    fn connect(&mut self) -> Result<(), Box<dyn Error>> {
        println!("[{}] Connecting to exchange...", self.exchange_name);
        self.is_connected = true;
        Ok(())
    }
    
    fn listen(&mut self) -> Result<(), Box<dyn Error>> {
        if !self.is_connected {
            return Err("Not connected to exchange".into());
        }
        println!("[{}] Listening for market data...", self.exchange_name);
        Ok(())
    }
    
    fn process_message(&self, raw_data: &str) -> Result<MarketData, Box<dyn Error>> {
        // Basic placeholder implementation
        Ok(MarketData {
            symbol: "UNKNOWN".to_string(),
            timestamp: 0,
            data_type: DataType::Other("raw".to_string()),
            raw_payload: raw_data.to_string(),
        })
    }
    
    fn send_to_strategy(&self, data: MarketData) -> Result<(), Box<dyn Error>> {
        println!("[{}] Sending data to strategy: {:?}", self.exchange_name, data.data_type);
        Ok(())
    }
    
    fn disconnect(&mut self) -> Result<(), Box<dyn Error>> {
        println!("[{}] Disconnecting from exchange...", self.exchange_name);
        self.is_connected = false;
        Ok(())
    }
}
