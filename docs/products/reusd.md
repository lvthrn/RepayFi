# reUSD

> Rebasing dollar backed 1:1 by RWA.

## reUSD route and yield source (mindmap)

![reUSD route and yield source — handwritten mindmap](../assets/mindmaps/reusd.svg)

```text
Deposit RWA 1:1 -> mint reUSD at $1 (wrapper holds only backing RWA)
        |
        v  backing earns
T-bill / money-fund yield about 3.9-4.1% variable (only source; no LP/synthetic leg inside)
        |
        v  keeper distributes
Index rises, balance grows, price stays $1 -> pools / collateral / fixed-rate markets
        |
        v  exit
Redeem to RWA any time, minus 0.1% fee
```

Honest status: testnet backing is mock mTBILL, distribution keeper/admin-driven, distribute_yield sandwich disclosed; mainnet backing (USDY first, then BENJI/eurSAFO with issuer approval) is the last roadmap step.

## How it works

- Deposit RWA 1:1, mint reUSD pegged $1
- Yield as rebasing balance growth; price stays $1
- Redeem instantly to RWA minus 0.1% fee, no lockup, no minimum

## Design

- Pure wrapper: no CDP, no synthetic or LP contamination inside
- Composability outside: Soroswap pools live testnet, Blend pool on-ice, Aquarius and Spectra roadmap
- APY about 3.9-4.1% variable, pure RWA sources

## Risks

- distribute_yield sandwich disclosed; snapshot/vesting mitigation roadmap
- Testnet backing mock mTBILL, keeper-driven yield

## Structure
- Shares x index accounting, pure 1:1, redeem minus 0.1%

## Where yield comes from
- Backing RWA fund yield about 3.9-4.1% variable; mock testnet

## An alternative, not a replacement
- Holding RWA directly, lending, and crypto borrowing each serve their use cases
- reUSD offers an alternative format: rebasing $1 RWA yield that moves through pools and lending

## Composability live and created
- Soroswap pools live testnet; Blend on-ice; Aquarius registry gate
