# Welcome to RepayFi

> Deposit T-bills, borrow liquid, and let yield pay the debt itself.

## About RepayFi

DeFi is not simple, and pretending otherwise helps no one.

RepayFi takes the hardest part of borrowing against T-bills — watching the
loan, timing repayments, keeping the health factor safe — and lets vault
yield do that work automatically. What remains is still crypto: a wallet to
connect, a network to get right, collateral and health factor to understand,
and liquidation that is real if a position is left to rot. On top of that sit
the pieces that make RepayFi more than a borrow button: six vaults with
different sleeves, self-repaying debt, reUSD as the liquid $1 form of RWA
yield, and optional xvRWA leveraged yield. Each is explained in these docs
before you deposit, including what is mock, admin-run, or not live yet. If a
number here ever looks too clean, the disclosure pages say why.

## What is RepayFi?
RepayFi lets you borrow against Stellar RWA without selling it. Deposit yield-bearing RWA into a vault, borrow liquid stablecoin to your wallet, and let vault yield erode the debt until it reaches zero. Wrap RWA into rebasing reUSD, or leverage yield with xvRWA, no liquidation price.

## Borrowing, two ways (mindmap)

Same start both sides: deposit $1,000, borrow $500.

```text
NORMAL DEFI BORROW                 REPAYFI
------------------                 -------
Deposit $1,000                     Deposit $1,000 RWA
  collateral sits idle               collateral goes to work in a vault
        |                                  |
Borrow $500                        Borrow $500 liquid
  interest ticks against you         straight to your wallet, spendable
        |                                  |
YOU watch it                       VAULT YIELD does the watching
  health factor, prices,             yield pays interest first,
  liquidation line, every day        then principal, every epoch
        |                                  |
YOU repay from your pocket         DEBT ERODES BY ITSELF
  after a year: $500 + interest      illustrative year at ~8% yield:
  [####################]             $500 -> ~$424  [################-   ]
        |                                  |
Miss it -> liquidation             Debt -> $0, collateral still yours
  collateral sold to cover loan      health factor improves as loan shrinks
```

Projection is illustrative, not a promise: vault yields are targets and
vary, borrow rates move, and liquidation is still possible if collateral
value falls hard. The difference is who does the work — in normal DeFi you
repay and watch; in RepayFi the yield does.

## The problem
- Stellar holds about $4.25B tokenized RWA: eurSAFO ~$1.96B, BENJI ~$1.03B, USDY ~$542M
- DeFi on Stellar is about $141-190M; assets arrived, DeFi layer did not
- Of about 467M USDY only about 5.9M is in contracts; cash means selling
- Restricted, rising-price yield cannot sit in stable pools or lending
- Leveraged yield on volatile collateral liquidates; T-bill yield does not gap

## What it does
- Idle RWA productive: deposit once, sleeves work it, borrow liquid without selling
- Cash without exit: liquid borrow in wallet, collateral keeps earning
- Debt pays itself: yield to interest then principal, HF rises
- Format fixed: reUSD rebases at $1 for pools, lending, fixed-rate
- Leverage without liquidation: xvRWA funding-rate leverage

## How it works
1. Deposit RWA into a vault, receive vRWA
2. Borrow liquid up to 50% (Altcoin Maxi 30%)
3. Keeper routes yield to debt: interest first, then principal
4. Debt erodes to zero, or exit any time
5. Or wrap into reUSD, or take xvRWA leveraged yield

## How the products connect
- Vaults work RWA, issue vRWA
- Liquid borrow: spendable stablecoin, collateral keeps earning
- reUSD: rebasing $1 wrapper for pools, collateral, fixed-rate markets
- xvRWA: 2x/3x leveraged yield, no liquidation price
- Points: TBA
