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
- **BlendUSDC** the dollar asset in Blend's testnet pool, priced $1 there; a testnet token, not Circle USDC, no 1:1 cash redemption. Mainnet plan: borrow direct USDC
- **Health factor** top-up guard 1.25, liquidation below 1.0
- **Sleeve** one allocation leg inside a vault
- **Keeper** triggers accrue-and-repay; admin today, disclosed
- **Points** TBA

## FAQ

- Is APR risk-free? No. Variable, sources named per sleeve, points TBA.
- Is reUSD a CDP? No. Pure 1:1 wrapper, no collateral ratio, no liquidation.
- Can xvRWA liquidate? No liquidation price; risk is funding drag and NAV.
- Why BlendUSDC, not USDC? The borrow comes from the Blend pool, and its testnet dollar reserve is BlendUSDC, a testnet token priced $1 in the pool. It is not Circle USDC and cannot be redeemed 1:1 for real dollars. On mainnet the plan is direct USDC borrow; roadmap, not live.
- Can I borrow XLM or another alt instead? Not today. Borrow is stablecoin-only so the debt stays predictable and yield can erode it on schedule. A volatile borrowed asset can rally and grow the debt faster than yield repays it. Alt borrow is a roadmap option with separate caps and risk disclosure.
- What about yield-bearing tokens or stocks? Roadmap, in isolated markets segregated from the core vaults: yield-bearing RWA as collateral borrowing stablecoin first, then yield-bearing or alt borrow, then tokenized stocks/ETFs as collateral or borrow asset. Volatile debt sits outside the self-repay promise, and stocks need issuer approval, market-hours-aware liquidation and the lowest caps. See the roadmap page.
