# Roadmap

> Not live, disclosed, in order.

## 1. Composability and liquidity

- Blend borrowing against reUSD, Aquarius listing, reUSD LP pools.
- Spectra PT/YT: a permissionless fixed-rate market for reUSD yield.
  Spectra is live on Stellar mainnet and anyone can create a PT/YT market
  for a yield-bearing asset, so this needs no one's permission.
- RWA 4pool (reUSD/USDY/BENJI/eurSAFO) for cheap RWA exit, honest about
  ~3.6% base yield plus fees; a permissionless variant first if
  restricted-asset controls block it.

## 2. Any-token and cross-chain entry: vault deposits and reUSD mint

Today both doors take RWA only: vaults accept the RWA deposit asset
(mock mTBILL on testnet) and reUSD mints 1:1 from RWA. If you hold USDC,
EURC or XLM, you swap somewhere else first and come back. The roadmap
removes that detour, without changing what backs anything:

- Vault deposit with other tokens: pay USDC, EURC, XLM or another listed
  Stellar token and a one-transaction router swaps it into the vault's RWA
  deposit asset, then deposits. You see the quote first — route, fees,
  price impact and a minimum-received floor — and the transaction aborts
  rather than fill below that floor. Stablecoins first; volatile entry
  tokens like XLM get tighter slippage caps and per-token size limits.
- reUSD mint with other tokens: pay USDC, EURC, XLM or another listed
  token, the router swaps into RWA and wraps it into reUSD in the same
  transaction. Redeem can run in reverse, swapping out to the token you
  want. The swap is only the entry route: reUSD backing stays pure RWA,
  the $1 peg and rebasing yield are unchanged, and no other token ever
  sits behind reUSD.
- After the swap, positions are identical to today: collateral is RWA,
  borrow caps and health factor work the same, and the entry token adds
  no ongoing collateral risk once it is converted.
- Cross-chain entry (roadmap, not tested yet): deposit into a vault or mint reUSD starting from
  another chain, without manually bridging and swapping first. Pay an
  asset on a supported source chain (stablecoins first, for example USDC
  or EURC on an EVM chain or Solana); an aggregator or bridge route —
  Jumper / LI.FI, LayerZero-enabled routes, or another audited bridge
  where a Stellar route actually exists — delivers a Stellar asset
  (USDC, EURC or XLM), and the local router then swaps into RWA and
  deposits or wraps in the same flow. Exit runs in reverse: redeem or
  unwind, swap out, bridge back. The bridge is only transport: vault
  collateral stays RWA, reUSD backing stays pure RWA, and no position is
  credited until the bridged funds have finalized on Stellar and the
  RWA conversion has filled at or above the minimum-received floor.
- Prerequisites: deep RWA and reUSD pools to swap through (the 4pool
  above), router aggregation across Soroswap and Aquarius, price-impact
  caps that refuse thin routes instead of filling at a bad price,
  all-or-nothing execution so a failed leg never leaves a half-deposit,
  and issuer allowlist or KYC checks where the underlying RWA is
  restricted — a swap route does not bypass issuer controls.
- Cross-chain prerequisites and risks, stated plainly: bridges add
  contract, relayer, solver and wrapped-asset risk that a same-chain
  swap does not have, plus source-chain finality and reorg risk,
  delayed or stuck transfers, quote expiry while a bridge is in flight,
  and destination trustline and gas handling on Stellar. So routes are
  allowlisted one by one (native assets preferred over wrapped where
  possible), with per-chain, per-bridge and per-asset caps, finality
  confirmation before crediting, a timeout and refund path for transfers
  that never arrive, and route, fees, bridge provider and expected time
  shown before signing. A failed bridge leg must never touch existing
  vault collateral or reUSD backing; at worst the entry does not happen
  and the user is refunded or left holding the bridged Stellar asset.

## 3. Own borrow pool and LP

Today the loan comes from Blend's pool. Next, RepayFi runs its own borrow
pool so vault borrowers are not limited by one external pool's liquidity
or listing decisions.

- LPs supply USDC or EURC to the RepayFi borrow pool and earn the borrow
  interest plus fees. LP shares are withdrawable subject to pool
  utilization, like any lending pool.
- Vault positions draw liquid stablecoin from this pool against working
  RWA collateral; the vault yield still erodes the debt, same as today.
- Before it opens: a utilization-based rate curve, per-vault borrow caps,
  a reserve factor, and a bad-debt backstop sized to the caps.
- The pool is segregated from vault collateral. If the pool ever takes a
  loss, it stays with the pool and its LPs; it cannot drain the T-bill
  vaults, and vault depositors do not backstop LP losses.
- Blend stays as a parallel venue. The own pool is an addition for
  capacity and rate control, not a claim that external pools are replaced,
  and it is not live yet.

## 4. Trustless keeper

Today an admin keeper runs the self-repay ticks (accrue yield, convert,
repay) and holds the borrow-asset balance it repays from. That is
disclosed and it is the main trust assumption left. The goal is anyone
can run the ticks and get paid for it:

- Permissionless keeper execution: any account can trigger a tick and
  earns a small bounty taken from the yield it converts, so self-repay
  does not depend on RepayFi being online or funded.
- Yield distribution by holder snapshot, or linear index vesting per
  ledger, closing the distribute_yield sandwich window (mint before a
  distribution, redeem after, capture yield not earned).
- Oracle-band enforcement inside keeper execution: a stale or
  out-of-band price aborts the tick instead of executing at a bad price.

## 5. Isolated borrow markets: alt, yield-bearing, stocks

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

## 6. Safety and mainnet

- Liquidation hardening: partial liquidation and auto-deleverage on stale
  oracle.
- Direct USDC borrow on mainnet. Testnet borrows BlendUSDC, Blend's
  testnet dollar token, not Circle USDC.
- Mainnet multi-issuer backing, last: reUSD backing from mock mTBILL to
  live Stellar RWA, subject to issuer approval. The final step, not a
  near-term promise.
