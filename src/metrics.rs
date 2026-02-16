use prometheus::{Encoder, TextEncoder, Counter, Gauge, Histogram, Registry, opts};
use prometheus::core::Collector;
use lazy_static::lazy_static;

lazy_static! {
    pub static ref REGISTRY: Registry = Registry::new();
    
    // Hyperliquid bid/ask prices
    pub static ref HL_BID_PRICE: Gauge = Gauge::new(
        "hl_bid_price_usd",
        "Current Hyperliquid best bid price in USD"
    ).unwrap();
    
    pub static ref HL_ASK_PRICE: Gauge = Gauge::new(
        "hl_ask_price_usd",
        "Current Hyperliquid best ask price in USD"
    ).unwrap();
    
    // DEX price gauge
    pub static ref DEX_PRICE: Gauge = Gauge::new(
        "dex_price_usd",
        "Current DEX pool price in USD"
    ).unwrap();
    
    // Directional spread metrics (more realistic for arbitrage)
    pub static ref SPREAD_BUY_HL_SELL_DEX: Gauge = Gauge::new(
        "spread_buy_hl_sell_dex_bps",
        "Spread in bps for buying on HL (ask) and selling on DEX (dex_price - hl_ask)"
    ).unwrap();
    
    pub static ref SPREAD_BUY_DEX_SELL_HL: Gauge = Gauge::new(
        "spread_buy_dex_sell_hl_bps",
        "Spread in bps for buying on DEX and selling on HL (bid) (hl_bid - dex_price)"
    ).unwrap();
    
    // Legacy price diff (for backward compatibility)
    pub static ref PRICE_DIFF_BPS: Gauge = Gauge::new(
        "price_diff_bps",
        "Price difference in basis points between DEX and Hyperliquid mid-price"
    ).unwrap();
    
    // Arbitrage opportunities counter
    pub static ref ARB_OPPORTUNITIES: Counter = Counter::new(
        "arb_opportunities_total",
        "Total number of arbitrage opportunities detected"
    ).unwrap();
    
    // Execution commands sent
    pub static ref EXECUTION_COMMANDS: Counter = Counter::new(
        "execution_commands_total",
        "Total number of execution commands sent to executor"
    ).unwrap();
    
    // Expected profit histogram
    pub static ref EXPECTED_PROFIT_BPS: Histogram = Histogram::with_opts(
        prometheus::HistogramOpts::new(
            "expected_profit_bps",
            "Distribution of expected profit in basis points"
        ).buckets(vec![5.0, 10.0, 15.0, 25.0, 50.0, 75.0, 100.0, 150.0, 200.0])
    ).unwrap();
}

pub fn register_metrics() {
    REGISTRY.register(Box::new(HL_BID_PRICE.clone())).unwrap();
    REGISTRY.register(Box::new(HL_ASK_PRICE.clone())).unwrap();
    REGISTRY.register(Box::new(DEX_PRICE.clone())).unwrap();
    REGISTRY.register(Box::new(SPREAD_BUY_HL_SELL_DEX.clone())).unwrap();
    REGISTRY.register(Box::new(SPREAD_BUY_DEX_SELL_HL.clone())).unwrap();
    REGISTRY.register(Box::new(PRICE_DIFF_BPS.clone())).unwrap();
    REGISTRY.register(Box::new(ARB_OPPORTUNITIES.clone())).unwrap();
    REGISTRY.register(Box::new(EXECUTION_COMMANDS.clone())).unwrap();
    REGISTRY.register(Box::new(EXPECTED_PROFIT_BPS.clone())).unwrap();
}

pub fn gather_metrics() -> String {
    let encoder = TextEncoder::new();
    let metric_families = REGISTRY.gather();
    let mut buffer = vec![];
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}
