# Self-repayment

> How vault yield erodes your debt to zero.

## What it is
- Deposit RWA, borrow liquid, yield routed to debt interest first then principal
- Toggleable; HF protection forced below threshold

## Structure
- Collateral vRWA, debt liquid stablecoin 0.82% reference, cap 50% (Altcoin Maxi 30%)
- The loan comes from the Blend pool, not the vault; the vault holds collateral and earns
- Testnet debt asset is BlendUSDC, Blend's testnet dollar token priced $1 in the pool: not Circle USDC, no 1:1 redemption for real dollars. Mainnet plan is direct USDC borrow
- Stablecoin-only borrow: a volatile alt debt could rally faster than yield repays it and break the payoff schedule; alt borrow is roadmap, with its own caps and risk disclosure
- Roadmap isolated markets (yield-bearing collateral/borrow, alt borrow, tokenized stocks as collateral or borrow asset) are segregated from these vaults; volatile debt is outside the self-repay promise, no payoff date
- HF guard 1.25, liquidation below 1.0, keeper ticks

## How it works
1. Deposit $1000 Edge, borrow $500 liquid
2. Yield about $8.11/month, interest about $0.34/month
3. Keeper repays interest then about $7.77 principal
4. Principal falls, interest shrinks, payoff about month 64 constant rates
5. Exit early any time

## Where repayment comes from
- Sleeve yield minus borrow rate spread; points TBA

## Scenarios and risks
- APR halves, borrow 5%, NAV -10/-20%, OFF mode; spread inversion, keeper admin, mock disclosed
