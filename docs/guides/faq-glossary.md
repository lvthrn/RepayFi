# FAQ and glossary

> Terms used across RepayFi.

## Glossary

- **RWA** tokenized T-bills and money funds; mainnet USDY/BENJI/eurSAFO, testnet mock mTBILL
- **Vault** works RWA deposits in sleeves, issues vRWA receipt
- **vRWA** vault receipt, NAV rises with yield, redeem at NAV
- **reUSD** pure 1:1 RWA wrapper, $1 peg, rebasing balance, redeem minus 0.1%
- **xvRWA** 2x/3x unliquidable leveraged token, optional, Edge only
- **Self-repay** yield routed to debt, interest first then principal
- **Liquid borrow** stablecoin lands in your wallet; leverage is internal
- **Health factor** top-up guard 1.25, liquidation below 1.0
- **Sleeve** one allocation leg inside a vault
- **Keeper** triggers accrue-and-repay; admin today, disclosed
- **Points** leaderboard only, excluded from APR, no token promise

## FAQ

- Is APR risk-free? No. Variable, sources named per sleeve, points excluded.
- Is reUSD a CDP? No. Pure 1:1 wrapper, no collateral ratio, no liquidation.
- Can xvRWA liquidate? No liquidation price; risk is funding drag and NAV.
