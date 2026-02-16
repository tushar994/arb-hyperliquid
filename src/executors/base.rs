use std::error::Error;

/// Trait defining the interface for transaction executors
pub trait Executor {
    /// Execute multiple transactions atomically
    /// All transactions must succeed or all will be rolled back
    fn execute_transactions(&mut self, transactions: Vec<TransactionRequest>) 
        -> Result<ExecutionResult, Box<dyn Error>>;
    
    /// Verify that all transactions were executed successfully
    fn verify_execution(&self, execution_ids: &[String]) -> Result<bool, Box<dyn Error>>;
    
    /// Rollback/reverse executed transactions
    fn rollback(&mut self, execution_ids: Vec<String>) -> Result<(), Box<dyn Error>>;
    
    /// Check the status of pending transactions
    fn check_status(&self, execution_id: &str) -> Result<TransactionStatus, Box<dyn Error>>;
}

/// Request to execute a transaction
#[derive(Debug, Clone)]
pub struct TransactionRequest {
    pub id: String,
    pub exchange: String,
    pub symbol: String,
    pub side: TxSide,
    pub quantity: f64,
    pub price: Option<f64>, // None for market orders
}

#[derive(Debug, Clone)]
pub enum TxSide {
    Buy,
    Sell,
}

/// Result of transaction execution
#[derive(Debug)]
pub struct ExecutionResult {
    pub success: bool,
    pub executed_transactions: Vec<ExecutedTransaction>,
    pub failed_transactions: Vec<FailedTransaction>,
    pub needs_rollback: bool,
}

/// Successfully executed transaction
#[derive(Debug, Clone)]
pub struct ExecutedTransaction {
    pub request_id: String,
    pub execution_id: String,
    pub executed_price: f64,
    pub executed_quantity: f64,
    pub timestamp: u64,
}

/// Failed transaction
#[derive(Debug, Clone)]
pub struct FailedTransaction {
    pub request_id: String,
    pub error: String,
}

/// Status of a transaction
#[derive(Debug, Clone)]
pub enum TransactionStatus {
    Pending,
    Executed,
    Failed,
    RolledBack,
}

/// Base implementation of an Executor
pub struct BaseExecutor {
    pub name: String,
    pub executed_txs: Vec<ExecutedTransaction>,
    pub failed_txs: Vec<FailedTransaction>,
    pub max_retries: u32,
}

impl BaseExecutor {
    /// Create a new BaseExecutor instance
    pub fn new(name: String) -> Self {
        Self {
            name,
            executed_txs: Vec::new(),
            failed_txs: Vec::new(),
            max_retries: 3,
        }
    }
    
    /// Simulate executing a single transaction
    fn execute_single(&self, tx: &TransactionRequest) -> Result<ExecutedTransaction, String> {
        // Placeholder implementation - would actually call exchange API
        println!("[{}] Executing transaction: {} {} {} on {}", 
                 self.name, 
                 match tx.side {
                     TxSide::Buy => "BUY",
                     TxSide::Sell => "SELL",
                 },
                 tx.quantity,
                 tx.symbol,
                 tx.exchange);
        
        Ok(ExecutedTransaction {
            request_id: tx.id.clone(),
            execution_id: format!("exec_{}", tx.id),
            executed_price: tx.price.unwrap_or(100.0),
            executed_quantity: tx.quantity,
            timestamp: 0, // Would use actual timestamp
        })
    }
    
    /// Simulate reversing a transaction
    fn reverse_single(&self, tx: &ExecutedTransaction) -> Result<(), String> {
        println!("[{}] Reversing transaction: {}", self.name, tx.execution_id);
        Ok(())
    }
}

impl Executor for BaseExecutor {
    fn execute_transactions(&mut self, transactions: Vec<TransactionRequest>) 
        -> Result<ExecutionResult, Box<dyn Error>> {
        
        println!("[{}] Attempting to execute {} transactions atomically", 
                 self.name, transactions.len());
        
        let mut executed = Vec::new();
        let mut failed = Vec::new();
        
        // Try to execute all transactions
        for tx in &transactions {
            match self.execute_single(tx) {
                Ok(exec_tx) => {
                    executed.push(exec_tx.clone());
                    self.executed_txs.push(exec_tx);
                }
                Err(e) => {
                    failed.push(FailedTransaction {
                        request_id: tx.id.clone(),
                        error: e,
                    });
                    break; // Stop on first failure
                }
            }
        }
        
        let success = failed.is_empty() && executed.len() == transactions.len();
        let needs_rollback = !executed.is_empty() && !success;
        
        // If some succeeded but not all, rollback the successful ones
        if needs_rollback {
            println!("[{}] Partial execution detected. Rolling back {} transactions...", 
                     self.name, executed.len());
            
            let exec_ids: Vec<String> = executed.iter()
                .map(|tx| tx.execution_id.clone())
                .collect();
            
            if let Err(e) = self.rollback(exec_ids) {
                eprintln!("[{}] Rollback failed: {}", self.name, e);
            }
        }
        
        Ok(ExecutionResult {
            success,
            executed_transactions: executed,
            failed_transactions: failed,
            needs_rollback,
        })
    }
    
    fn verify_execution(&self, execution_ids: &[String]) -> Result<bool, Box<dyn Error>> {
        println!("[{}] Verifying {} executions...", self.name, execution_ids.len());
        
        // Placeholder: check if all execution IDs exist in our executed list
        let all_verified = execution_ids.iter().all(|id| {
            self.executed_txs.iter().any(|tx| &tx.execution_id == id)
        });
        
        Ok(all_verified)
    }
    
    fn rollback(&mut self, execution_ids: Vec<String>) -> Result<(), Box<dyn Error>> {
        println!("[{}] Rolling back {} transactions...", self.name, execution_ids.len());
        
        for exec_id in &execution_ids {
            if let Some(tx) = self.executed_txs.iter().find(|tx| &tx.execution_id == exec_id) {
                self.reverse_single(tx)?;
            }
        }
        
        // Remove rolled-back transactions from executed list
        self.executed_txs.retain(|tx| !execution_ids.contains(&tx.execution_id));
        
        println!("[{}] Rollback complete", self.name);
        Ok(())
    }
    
    fn check_status(&self, execution_id: &str) -> Result<TransactionStatus, Box<dyn Error>> {
        if self.executed_txs.iter().any(|tx| tx.execution_id == execution_id) {
            Ok(TransactionStatus::Executed)
        } else if self.failed_txs.iter().any(|tx| tx.request_id == execution_id) {
            Ok(TransactionStatus::Failed)
        } else {
            Ok(TransactionStatus::Pending)
        }
    }
}
