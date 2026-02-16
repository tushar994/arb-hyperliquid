# Testing the Listeners

This guide will help you test the Hyperliquid and DEX listeners to verify they are working correctly.

## Prerequisites

1. **Set environment variables**:
   ```bash
   # For Hyperliquid WebSocket (can use testnet or mainnet)
   export RPC_URL_WS="wss://api.hyperliquid.xyz/ws"
   
   # For Ethereum RPC (need a WebSocket provider like Alchemy, Infura, or local node)
   export ETH_RPC_URL_WS="wss://eth-mainnet.g.alchemy.com/v2/YOUR_API_KEY"
   ```

## Running the Listeners

Run the application:
```bash
cargo run
```

## What You Should See

### Initial Startup
```
=== Arbitrage System ===

--- Loading Configuration ---
✓ Configuration loaded successfully

--- Validating Configuration ---
✓ Configuration is valid

--- Configuration Summary ---
RPC URL: wss://api.hyperliquid-testnet.xyz/ws
Enabled strategies: 1

--- Starting Listeners for: HYPE/USDC Arbitrage ---

=== Listener Test Mode ===
Starting both listeners concurrently...
```

### Hyperliquid Listener Output
```
[HyperliquidListener] Connecting to wss://api.hyperliquid.xyz/ws...
[HyperliquidListener] ✓ Connected to Hyperliquid
[HyperliquidListener] ✓ Subscribed to HYPE orderbook

[HyperliquidListener] === INITIALIZATION MESSAGE ===
[HyperliquidListener] Coin: HYPE
[HyperliquidListener] Waiting for orderbook snapshot...

[HyperliquidListener] === ORDERBOOK UPDATE ===
[HyperliquidListener] Coin: HYPE
[HyperliquidListener] Top 3 Bids:
[HyperliquidListener]   1: 2.5 @ 18.45
[HyperliquidListener]   2: 1.2 @ 18.44
[HyperliquidListener]   3: 3.0 @ 18.43
[HyperliquidListener] Top 3 Asks:
[HyperliquidListener]   1: 1.5 @ 18.46
[HyperliquidListener]   2: 2.0 @ 18.47
[HyperliquidListener]   3: 1.8 @ 18.48
[HyperliquidListener] =========================
```

### DEX Listener Output
```
[DexListener] Connecting to wss://eth-mainnet.g.alchemy.com/v2/...
[DexListener] ✓ Connected to Ethereum node
[DexListener] ✓ Monitoring pool: 0xe712d505572b3f84c1b4deb99e1beab9dd0e23c9
[DexListener] ✓ Pair: HYPE/USDC

[DexListener] === INITIALIZATION MESSAGE ===
[DexListener] Current Block: 12345678
[DexListener] Pool Address: 0xe712d505572b3f84c1b4deb99e1beab9dd0e23c9
[DexListener] Token0: HYPE
[DexListener] Token1: USDC
[DexListener] Current Price: 18.45 USDC/HYPE
[DexListener] Tick: 74823
[DexListener] Status: Active & Monitoring
[DexListener] ==============================

[DexListener] ✓ Subscribed to pool events
[DexListener] Listening for swaps...

[DexListener] === SWAP EVENT DETECTED ===
[DexListener] Block: 12345679
[DexListener] Tx Hash: 0x...
[DexListener] Sender: 0x...
[DexListener] Recipient: 0x...
[DexListener] Raw Data Length: 160 bytes
[DexListener] Direction: HYPE ↔ USDC
[DexListener] ===========================
```

## Troubleshooting

### Hyperliquid Listener Issues
- **Connection fails**: Check your internet connection
- **No orderbook updates**: Verify the coin symbol in `config.toml` is correct (e.g., "HYPE", not "HYPE/USDC")
- **SSL/TLS errors**: May need to update tokio-tungstenite or system certificates

### DEX Listener Issues
- **Connection fails**: Verify your RPC_URL_WS is a valid WebSocket URL (starts with `wss://`)
- **No events**: 
  - Check that the pool address in config.toml is correct
  - Verify there's actual trading activity on the pool
  - Ensure your RPC provider supports event subscriptions
- **Rate limiting**: Some RPC providers limit WebSocket connections; consider using a dedicated node

## Next Steps

Once you verify both listeners are working:
1. They will continuously stream updates
2. Press `Ctrl+C` to stop
3. Next, we'll connect these listeners to strategies and executors
