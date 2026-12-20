# Oracle and health factor

> Where prices come from and when deleverage fires.

## Price sources
- Reflector testnet fiat and external feeds
- Own reUSD oracle at $1.00, SEP-40 style
- Mock NAV oracle for xvRWA, disclosed

## Health factor
- HF = collateral value against debt, on-chain guard
- Top-up guard at 1.25; liquidation below 1.0
- Claim capped by HF guard so claiming cannot self-liquidate

## Deleverage
- Spread below 0.8% or HF below 1.25: auto-unwind path
- HF protection forced ON below threshold regardless of toggles
- Partial liquidation and stale-oracle auto-deleverage are roadmap hardening

## Limits
- Oracle band and expiry checks; first set_price free within band disclosed
- Not field-tested on a truly liquidatable position
