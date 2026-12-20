# Keeper

> Who runs self-repay ticks today, and the trustless path.

## Today
- Admin keeper triggers accrue-and-repay ticks hourly for testing
- Keeper holds borrow-asset balance; preflights and aborts if short
- Funded by borrowing 20 BlendUSDC against 500 XLM on Blend TestnetV2
- Disclosed: keeper-funded, not trustless yield conversion yet

## Why it matters
- Without ticks, yield accrues but debt does not shrink
- Keeper timing also drives reUSD distribute_yield sandwich risk

## Roadmap
- Permissionless keeper paid from yield
- Snapshot or linear vesting for yield distribution
- Oracle-band enforcement in keeper execution
