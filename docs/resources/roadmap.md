# Roadmap

> Not live, disclosed, in order.

## Steps

- 1. reUSD composability: Blend borrowing, Aquarius listing, LP pools, Spectra PT/YT
- 2. RWA 4pool reUSD/USDY/BENJI/eurSAFO, honest ~3.6% base plus fees
- 3. Trustless keeper
- 4. Liquidation hardening
- 5. Mainnet multi-issuer backing, last, subject to issuer approval
- Direct USDC borrow on mainnet (testnet borrows BlendUSDC, Blend's testnet dollar token, not Circle USDC)

## Isolated borrow markets: alt, yield-bearing, stocks

Possible and connected to the vault, but each asset gets its own isolated
market, segregated from the core stablecoin self-repay vaults. A bad market
must not contaminate the T-bill vaults. None of this is live.

In order of closeness to what already works:

- Yield-bearing collateral first: post reUSD or another yield-bearing RWA
  token (USDY-style) as collateral and borrow stablecoin against it. This is
  the same shape as today, so self-repayment can still apply, with a haircut
  for depeg, issuer and smart-contract risk on the collateral.
- Yield-bearing borrow: borrow a yield-bearing stable token instead of plain
  stablecoin. The debt then grows with that token's index or rebase, so
  payoff is slower than the stablecoin schedule and the simulator has to
  model the index, not just the borrow rate.
- Alt borrow (XLM, BTC, SOL and similar): borrow the volatile asset itself,
  for example to hold or sell it without selling the RWA position. Volatile
  debt can rally faster than T-bill yield repays it, so this sits outside
  the self-repay promise: no payoff date, the user watches health factor,
  and yield only assists. Lower borrow caps than the stablecoin vaults,
  higher health-factor buffer, per-asset supply and borrow caps.
- Tokenized stocks and ETFs last, in two forms: as collateral (borrow
  stablecoin against a stock position, dividends where the issuer passes
  them through) and as a borrow asset (short exposure). Stocks add problems
  crypto assets do not have: market hours and overnight or weekend price
  gaps, corporate actions, issuer freeze and allowlist controls, oracle
  price versus underlying market price, and jurisdiction or KYC limits.
  That means the lowest caps, liquidation only when a real market is open
  and liquid, and issuer approval before any listing.

Every isolated market needs the same prerequisites before it opens: a
manipulation-resistant oracle (TWAP with staleness checks and a circuit
breaker), partial-liquidation keepers that are proven under stress, caps
sized to real exit liquidity, and a backstop for bad debt. Until those
exist for an asset, it stays on this page and out of the app.

## Not on the roadmap

- Tokenized-stock yield vaults that promise yield from stocks themselves
  (stocks above are collateral or borrow assets in isolated markets, not a
  yield source)
- Bring-your-own-vault
- APY that needs emissions or hidden leverage

## Composability roadmap
- Blend borrowing, Aquarius listing, LP pools, Spectra PT/YT, 4pool
