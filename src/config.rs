use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::Path;
use regex::Regex;

/// Main configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// WebSocket RPC URL for Hyperliquid
    pub rpc_url_ws: String,
    
    /// WebSocket RPC URL for Ethereum (for DEX events)
    pub eth_rpc_url_ws: String,
    
    /// Maximum concurrent strategies to run
    pub max_concurrent: u32,
    
    /// Cooldown period in seconds between strategy executions
    pub cooldown_secs: u64,
    
    /// Priority fee in gwei for gas
    pub priority_fee_gwei: f64,
    
    /// Hyperliquid taker fee in basis points
    pub hl_taker_fee_bps: f64,
    
    /// DEX gas fee in USD
    pub dex_gas_fee_usd: f64,
    
    /// Slippage tolerance in basis points
    pub slippage_bps: f64,
    
    /// List of strategy configurations
    pub strategies: Vec<StrategyConfig>,
}

/// Individual strategy configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StrategyConfig {
    /// Strategy name
    pub name: String,
    
    /// Whether this strategy is enabled
    pub enabled: bool,
    
    // DEX Configuration
    /// UniswapV3 pool address
    pub pool_address: String,
    
    /// UniswapV3 router address
    pub router_address: String,
    
    /// Pool fee tier (e.g., 3000 for 0.3%)
    pub fee: u32,
    
    // Token Configuration
    /// Token0 address (lower address in the pair)
    pub token0_address: String,
    
    /// Token1 address (higher address in the pair)
    pub token1_address: String,
    
    /// Token0 decimals
    pub token0_decimals: u8,
    
    /// Token1 decimals
    pub token1_decimals: u8,
    
    /// Token0 symbol
    pub token0_symbol: String,
    
    /// Token1 symbol
    pub token1_symbol: String,
    
    /// Whether token1 is the stablecoin (USDC/USDT)
    pub token1_is_stable: bool,
    
    // Hyperliquid Configuration
    /// Hyperliquid coin symbol (e.g., "HYPE", "@0")
    pub hyperliquid_coin: String,
    
    // Strategy Parameters
    /// Order size in USD
    pub order_size_usd: f64,
    
    /// Minimum profit in basis points to execute
    pub min_profit_bps: f64,
}

impl Config {
    /// Load configuration from a TOML file with environment variable substitution
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let content = fs::read_to_string(path)?;
        let substituted = Self::substitute_env_vars(&content)?;
        let config: Config = toml::from_str(&substituted)?;
        Ok(config)
    }
    
    /// Load configuration from a TOML string with environment variable substitution
    pub fn from_str(content: &str) -> Result<Self, Box<dyn Error>> {
        let substituted = Self::substitute_env_vars(content)?;
        let config: Config = toml::from_str(&substituted)?;
        Ok(config)
    }
    
    /// Substitute environment variables in the format ${VAR_NAME}
    fn substitute_env_vars(content: &str) -> Result<String, Box<dyn Error>> {
        let re = Regex::new(r"\$\{([A-Z_][A-Z0-9_]*)\}")?;
        let mut result = content.to_string();
        
        for cap in re.captures_iter(content) {
            let var_name = &cap[1];
            let value = std::env::var(var_name)
                .unwrap_or_else(|_| {
                    eprintln!("Warning: Environment variable '{}' not found, using empty string", var_name);
                    String::new()
                });
            
            let pattern = format!("${{{}}}", var_name);
            result = result.replace(&pattern, &value);
        }
        
        Ok(result)
    }
    
    /// Get all enabled strategies
    pub fn enabled_strategies(&self) -> Vec<&StrategyConfig> {
        self.strategies.iter().filter(|s| s.enabled).collect()
    }
    
    /// Validate the configuration
    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
        // Validate global settings
        if self.max_concurrent == 0 {
            return Err("max_concurrent must be greater than 0".into());
        }
        
        if self.priority_fee_gwei < 0.0 {
            return Err("priority_fee_gwei cannot be negative".into());
        }
        
        // Validate each strategy
        for (idx, strategy) in self.strategies.iter().enumerate() {
            if strategy.order_size_usd <= 0.0 {
                return Err(format!("Strategy {}: order_size_usd must be positive", idx).into());
            }
            
            if strategy.min_profit_bps < 0.0 {
                return Err(format!("Strategy {}: min_profit_bps cannot be negative", idx).into());
            }
            
            if strategy.token0_decimals > 18 || strategy.token1_decimals > 18 {
                return Err(format!("Strategy {}: token decimals cannot exceed 18", idx).into());
            }
            
            // Validate addresses are not empty
            if strategy.pool_address.is_empty() || strategy.router_address.is_empty() {
                return Err(format!("Strategy {}: addresses cannot be empty", idx).into());
            }
            
            if strategy.token0_address.is_empty() || strategy.token1_address.is_empty() {
                return Err(format!("Strategy {}: token addresses cannot be empty", idx).into());
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_env_var_substitution() {
        unsafe {
            std::env::set_var("TEST_RPC_URL", "wss://test.example.com");
        }
        
        let config_str = r#"
            rpc_url_ws = "${TEST_RPC_URL}"
            max_concurrent = 1
            cooldown_secs = 15
            priority_fee_gwei = 2.0
            hl_taker_fee_bps = 2.0
            dex_gas_fee_usd = 0.0001
            slippage_bps = 100.0
            
            [[strategies]]
            name = "Test Strategy"
            enabled = true
            pool_address = "0x123"
            router_address = "0x456"
            fee = 3000
            token0_address = "0xaaa"
            token1_address = "0xbbb"
            token0_decimals = 18
            token1_decimals = 6
            token0_symbol = "TOKEN0"
            token1_symbol = "TOKEN1"
            token1_is_stable = true
            hyperliquid_coin = "TEST"
            order_size_usd = 20.0
            min_profit_bps = 15.0
        "#;
        
        let config = Config::from_str(config_str).unwrap();
        assert_eq!(config.rpc_url_ws, "wss://test.example.com");
        assert_eq!(config.strategies.len(), 1);
        assert_eq!(config.strategies[0].name, "Test Strategy");
        
        unsafe {
            std::env::remove_var("TEST_RPC_URL");
        }
    }
    
    #[test]
    fn test_config_validation() {
        let config_str = r#"
            rpc_url_ws = "wss://test.example.com"
            max_concurrent = 1
            cooldown_secs = 15
            priority_fee_gwei = 2.0
            hl_taker_fee_bps = 2.0
            dex_gas_fee_usd = 0.0001
            slippage_bps = 100.0
            
            [[strategies]]
            name = "Valid Strategy"
            enabled = true
            pool_address = "0x123"
            router_address = "0x456"
            fee = 3000
            token0_address = "0xaaa"
            token1_address = "0xbbb"
            token0_decimals = 18
            token1_decimals = 6
            token0_symbol = "TOKEN0"
            token1_symbol = "TOKEN1"
            token1_is_stable = true
            hyperliquid_coin = "TEST"
            order_size_usd = 20.0
            min_profit_bps = 15.0
        "#;
        
        let config = Config::from_str(config_str).unwrap();
        assert!(config.validate().is_ok());
    }
}
