# Vaults

> Deposit RWA, borrow liquid, debt pays itself.

## How it works

- 1. Deposit RWA, receive vRWA; vault works the deposit in sleeves
- 2. Borrow liquid up to the cap (50%, Altcoin Maxi 30%)
- 3. Keeper tick routes yield to debt: interest first, then principal
- 4. Exit any time, or let debt erode to zero

## Vaults

- Edge 9.73% max borrow 50%
- Moderate 7.79% max 50%
- rwaEUR 6.26% max 50%
- Basket 8.11% max 50%
- Stable Delta 11.56% at 2x internal leverage, max 50%
- Altcoin Maxi 8.50% target, 7-11% range, max 30% default 20%

## Example

- Edge deposit $1000 borrow 50%: yield $8.11/mo, interest $0.34/mo, net $7.77/mo, payoff month 64
- Estimate only; APR variable

## Structure
- 6 Soroban vaults, sleeve allocation, borrow cap, vRWA receipt, HF guard 1.25/1.0
- Strategy locks at deposit

## Where yield comes from
- Named sleeves per vault, variable APR, points TBA, testnet disclosed

## Vault routes and yield sources (mindmap)

Percentages are the target sleeve mix; sleeve APRs are a Dec 2026 snapshot, contribution is mix x sleeve APR. All APRs are variable targets, none risk-free, points TBA. Honest status: testnet collateral is mock mTBILL, keeper is admin-run, live sleeve routing is mainnet roadmap — maps show the designed route, not live mainnet allocation.

### rwaUSD Edge — 9.73% target · borrow cap 50%

![rwaUSD Edge route and yield sources — handwritten mindmap](../assets/mindmaps/vault-edge.svg)
```text
Deposit RWA -> vRWA + liquid borrow to wallet (up to cap)
        |
        +-- splits into sleeves:
        |     20% Core RWA T-bill: deJTRSY hold — fund/T-bill yield 3.35% → +0.67%
        |     40% PT loop 4x: Spectra PT fixed yield, Blend borrow spread 16.00% → +6.40%
        |     20% Stable LP: Aquarius USDC/EURC fees + AQUA incentives 8.50% → +1.70%
        |     15% EURC carry: borrow EURC 0.53%, hold USD yield, FX spread 6.00% → +0.90%
        |     5% Buffer: USDC idle 1.12% → +0.06%, instant redeem
        |
        v  yield collected
Keeper tick -> debt (interest first, then principal), or NAV rises if self-repay off
```
Rate + FX risk, HF guard 1.25, unwind if spread <0.8%.

### rwaUSD Moderate — 7.79% target · borrow cap 50%

![rwaUSD Moderate route and yield sources — handwritten mindmap](../assets/mindmaps/vault-moderate.svg)
```text
Deposit RWA -> vRWA + liquid borrow to wallet (up to cap)
        |
        +-- splits into sleeves:
        |     40% Core RWA T-bill: deJTRSY hold — fund/T-bill yield 3.35% → +1.34%, never levered
        |     30% PT loop 3x: Spectra PT fixed yield, Blend borrow spread 13.95% → +4.19%
        |     20% Stable LP: Aquarius stable fees + AQUA incentives 8.50% → +1.70%
        |     5% reUSD LP: reUSD/USDC pool fees 10.00% → +0.50%, exit liquidity
        |     5% Buffer: USDC idle 1.12% → +0.06%
        |
        v  yield collected
Keeper tick -> debt (interest first, then principal), or NAV rises if self-repay off
```
Lower leverage than Edge, borrower/venue risk remains.

### rwaEUR — 6.26% target · borrow cap 50%

![rwaEUR route and yield sources — handwritten mindmap](../assets/mindmaps/vault-eur.svg)
```text
Deposit RWA -> vRWA + liquid borrow to wallet (up to cap)
        |
        +-- splits into sleeves:
        |     30% Core RWA T-bill: USD yield anchor 3.35% → +1.01%
        |     40% EURC carry loop: borrow EURC 0.53%, hold USD RWA, FX spread 9.50% → +3.80%
        |     20% EURC stable LP: Aquarius EURC/USDC fees 7.00% → +1.40%
        |     10% Buffer: EURC idle 0.53% → +0.05%
        |
        v  yield collected
Keeper tick -> debt (interest first, then principal), or NAV rises if self-repay off
```
EUR/USD guard 5%; carry can invert if EUR strengthens or EURC rates rise.

### Basket — 8.11% blended target · borrow per vault

![Basket route and yield sources — handwritten mindmap](../assets/mindmaps/vault-basket.svg)
```text
Deposit RWA -> vRWA + liquid borrow to wallet (up to cap)
        |
        +-- splits into sleeves:
        |     40% rwaUSD Edge: PT loop + stable LP + EURC carry 9.73% → +3.89%
        |     30% rwaUSD Moderate: core RWA + PT loop + stable LP 7.79% → +2.34%
        |     30% rwaEUR: EURC FX carry + stable LP 6.26% → +1.88%
        |
        v  yield collected
Keeper tick -> debt (interest first, then principal), or NAV rises if self-repay off
```
Rebalances at 5% drift; can sell into weakness. Yield is only the blended vault yield, no extra source.

### Stable Delta — 11.56% target at 2x internal leverage · borrow cap 50%

![Stable Delta route and yield sources — handwritten mindmap](../assets/mindmaps/vault-stable.svg)
```text
Deposit RWA -> vRWA + liquid borrow to wallet (up to cap)
        |
        +-- splits into sleeves:
        |     30% Gami earnUSDC: curated stable vault yield 10.00% → +3.00%, curator risk
        |     25% Ethena sUSDe: delta-neutral funding + staking 5.02% → +1.26%, funding can go negative
        |     20% Ondo USDY: T-bill fund yield 3.81% → +0.76%, non-US, slow small redeem
        |     20% PYUSD/USDC LP: Aquarius stable pool fees 6.04% → +1.21%
        |     5% Buffer: USDC idle 0.82% → +0.04%
        |
        v  yield collected
Keeper tick -> debt (interest first, then principal), or NAV rises if self-repay off
```
2x internal leverage at 0.82% borrow reference lifts 6.19% toward 11.56%; borrow spike compresses fastest here.

### Altcoin Maxi — 8.50% target, 7-11% variable · borrow cap 30%, default 20%

![Altcoin Maxi route and yield sources — handwritten mindmap](../assets/mindmaps/vault-altcoin.svg)
```text
Deposit RWA -> vRWA + liquid borrow to wallet (up to cap)
        |
        +-- splits into sleeves:
        |     35% XLM/USDC LP: Aquarius fees + AQUA incentives 7.54% → +2.64%, rewards auto-sold
        |     25% xSolvBTC/SolvBTC: yield-bearing BTC incentives in XLM 5.68% → +1.42%
        |     15% XLM/AQUA LP: small-pool fees/incentives 15-41% → +2.25-6.15%, capped
        |     20% Ondo USDY: T-bill anchor 3.81% → +0.76%
        |     5% Buffer: USDC idle 0.82% → +0.04%
        |
        v  yield collected
Keeper tick -> debt (interest first, then principal), or NAV rises if self-repay off
```
APR excludes altcoin price gains/losses; XLM/BTC drawdown and IL are real, hence the 30% borrow cap.
