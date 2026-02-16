use tokio::sync::mpsc;
use crate::messages::{ExecutionCommand, ExecutionAction};

/// Executor that receives commands from strategy and executes them
pub struct ArbitrageExecutor {
    pub name: String,
}

impl ArbitrageExecutor {
    pub fn new(name: String) -> Self {
        Self { name }
    }
    
    /// Run the executor, receiving execution commands
    pub async fn run(self, mut command_rx: mpsc::Receiver<ExecutionCommand>) {
        println!("[Executor:{}] Starting...", self.name);
        
        while let Some(command) = command_rx.recv().await {
            self.handle_command(command).await;
        }
        
        println!("[Executor:{}] Command channel closed, shutting down", self.name);
    }
    
    async fn handle_command(&self, command: ExecutionCommand) {
        println!("\n[Executor:{}] === EXECUTION COMMAND RECEIVED ===", self.name);
        println!("[Executor:{}] Strategy: {}", self.name, command.strategy_name);
        
        match command.action {
            ExecutionAction::BuyDexSellHl { 
                amount_usd, 
                dex_price, 
                hl_price, 
                expected_profit_bps 
            } => {
                println!("[Executor:{}] Action: Buy on DEX, Sell on Hyperliquid", self.name);
                println!("[Executor:{}]   Amount: ${}", self.name, amount_usd);
                println!("[Executor:{}]   Buy at: ${:.4} (DEX)", self.name, dex_price);
                println!("[Executor:{}]   Sell at: ${:.4} (Hyperliquid)", self.name, hl_price);
                println!("[Executor:{}]   Expected Profit: {:.2} bps", self.name, expected_profit_bps);
                println!("[Executor:{}] ⚠️  Execution not yet implemented (TODO)", self.name);
            }
            ExecutionAction::BuyHlSellDex { 
                amount_usd, 
                hl_price, 
                dex_price, 
                expected_profit_bps 
            } => {
                println!("[Executor:{}] Action: Buy on Hyperliquid, Sell on DEX", self.name);
                println!("[Executor:{}]   Amount: ${}", self.name, amount_usd);
                println!("[Executor:{}]   Buy at: ${:.4} (Hyperliquid)", self.name, hl_price);
                println!("[Executor:{}]   Sell at: ${:.4} (DEX)", self.name, dex_price);
                println!("[Executor:{}]   Expected Profit: {:.2} bps", self.name, expected_profit_bps);
                println!("[Executor:{}] ⚠️  Execution not yet implemented (TODO)", self.name);
            }
        }
        
        println!("[Executor:{}] ===============================\n", self.name);
    }
}
