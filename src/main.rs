mod listeners;
mod strategies;
mod executors;
mod config;
mod messages;
mod metrics;

use listeners::{BaseListener, Listener};
use strategies::{BaseStrategy, Strategy, MarketDataInput, OrderLevel};
use executors::{BaseExecutor, Executor, TransactionRequest, TxSide};

use config::Config;
use listeners::{HyperliquidListener, DexListener};
use strategies::ArbitrageStrategy;
use executors::ArbitrageExecutor;
use tokio::sync::mpsc;
use hyper::{
    Body, Request, Response, Server, header,
    service::{make_service_fn, service_fn},
};
use std::convert::Infallible;

async fn metrics_handler(_req: Request<Body>) -> Result<Response<Body>, Infallible> {
    let metrics = metrics::gather_metrics();
    Ok(Response::builder()
        .header(header::CONTENT_TYPE, "text/plain; version=0.0.4")
        .body(Body::from(metrics))
        .unwrap())
}

#[tokio::main]
async fn main() {
    println!("=== Arbitrage System ===\n");
    
    // Register metrics
    println!("--- Initializing Metrics ---");
    metrics::register_metrics();
    println!("✓ Prometheus metrics registered");
    
    // Start metrics HTTP server
    let metrics_addr = ([0, 0, 0, 0], 9090).into();
    let metrics_service = make_service_fn(|_| async {
        Ok::<_, Infallible>(service_fn(metrics_handler))
    });
    
    println!("✓ Starting metrics server on http://0.0.0.0:9090/metrics");
    tokio::spawn(async move {
        if let Err(e) = Server::bind(&metrics_addr).serve(metrics_service).await {
            eprintln!("Metrics server error: {}", e);
        }
    });
    
    // Load configuration
    println!("--- Loading Configuration ---");
    let config = match Config::from_file("config.toml") {
        Ok(cfg) => {
            println!("✓ Configuration loaded successfully");
            cfg
        }
        Err(e) => {
            eprintln!("✗ Failed to load configuration: {}", e);
            return;
        }
    };
    
    // Validate configuration
    println!("\n--- Validating Configuration ---");
    match config.validate() {
        Ok(_) => println!("✓ Configuration is valid"),
        Err(e) => {
            eprintln!("✗ Configuration validation failed: {}", e);
            return;
        }
    }
    
    // Display configuration
    println!("\n--- Configuration Summary ---");
    println!("RPC URL: {}", config.rpc_url_ws);
    println!("ETH RPC URL: {}", config.eth_rpc_url_ws);
    println!("Enabled strategies: {}", config.enabled_strategies().len());
    
    // Start message-based architecture for first enabled strategy
    if let Some(strategy_config) = config.enabled_strategies().first() {
        println!("\n--- Initializing Message-Passing Architecture ---");
        println!("Strategy: {}", strategy_config.name);
        
        // Create channels
        let (orderbook_tx, orderbook_rx) = mpsc::channel(100);
        let (dex_tx, dex_rx) = mpsc::channel(100);
        let (executor_tx, executor_rx) = mpsc::channel(100);
        
        println!("✓ Created message channels");
        
        // Create components
        let hl_listener = HyperliquidListener::new(
            strategy_config.hyperliquid_coin.clone(),
            orderbook_tx,
        );
        
        let dex_listener = DexListener::new(
            strategy_config.pool_address.clone(),
            strategy_config.token0_symbol.clone(),
            strategy_config.token1_symbol.clone(),
            strategy_config.token0_decimals,
            strategy_config.token1_decimals,
            config.eth_rpc_url_ws.clone(),
            dex_tx,
        );
        
        let strategy = ArbitrageStrategy::new(
            strategy_config.name.clone(),
            strategy_config.min_profit_bps,
            strategy_config.order_size_usd,
        );
        
        let executor = ArbitrageExecutor::new(
            format!("Executor-{}", strategy_config.name),
        );
        
        println!("✓ Created listeners, strategy, and executor");
        
        println!("\n=== Starting All Tasks ===\n");
        
        // Spawn tasks
        let hl_task = tokio::spawn(async move {
            if let Err(e) = hl_listener.start().await {
                eprintln!("[HyperliquidListener] Error: {}", e);
            }
        });
        
        let dex_task = tokio::spawn(async move {
            if let Err(e) = dex_listener.start().await {
                eprintln!("[DexListener] Error: {}", e);
            }
        });
        
        let strategy_task = tokio::spawn(async move {
            strategy.run(orderbook_rx, dex_rx, executor_tx).await;
        });
        
        let executor_task = tokio::spawn(async move {
            executor.run(executor_rx).await;
        });
        
        // Wait for all tasks
        let _ = tokio::join!(hl_task, dex_task, strategy_task, executor_task);
        
    } else {
        eprintln!("No enabled strategies found in config!");
    }
}
