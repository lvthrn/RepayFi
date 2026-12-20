# xvRWA

> Leveraged RWA yield without a liquidation price.

## Why unliquidable

- Collateral is T-bill RWA: NAV rises slowly, does not gap
- Leverage internal, funded by funding rate, not a margin loan
- Redeems at NAV; no liquidation price exists
- Losses are funding drag and NAV, never a forced sale

## Terms

- 2x and 3x, optional, attached to Edge only, never the main lane
- Unliquidable is not risk-free; mock NAV oracle disclosed
