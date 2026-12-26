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

![Borrowing, two ways — handwritten mindmap](../assets/mindmaps/borrowing-two-ways.svg)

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

## Why RepayFi?

Stellar's tokenized RWA arrived before its DeFi layer: holders earn base
yield, but cash means selling, and restricted rising-price assets do not
fit stable pools or lending markets. RepayFi turns that idle, boring,
reliable yield into cash today and debt that pays itself.

The self-pay advantage: in normal DeFi borrowing, collateral usually sits
idle while interest compounds against you, so the loan gets heavier until
you repay it from your own pocket. RepayFi flips who does the work. The
collateral keeps earning inside the vault, and that yield is routed to the
loan automatically — interest first, so the debt cannot snowball, then
principal, so the balance actually shrinks. Every epoch the loan gets
lighter, loan-to-value falls and the health factor improves on its own,
instead of decaying while you watch prices. You keep ownership of the RWA,
get spendable cash today without selling, and the borrow becomes a
temporary liquidity bridge that amortizes itself rather than a liability
you must remember to service. See the
[mindmap above](#borrowing-two-ways-mindmap) for the two paths side by side.

## How RepayFi solves the problem

- Idle RWA becomes productive: deposit once, vault sleeves work it, borrow
  liquid without selling
- Cash without exit: liquid borrow lands in your wallet while collateral
  keeps earning
- Debt that pays itself: yield routes to interest then principal, health
  factor rises over time
- Format fixed: reUSD rebases at $1, so RWA yield fits pools, lending and
  fixed-rate markets
- Leverage without liquidation: xvRWA funding-rate leverage on
  non-gapping T-bill NAV

Why self-pay works here: the debt is stablecoin, so what you owe does not
rally against you, while T-bill and vault yield is a slow, steady dollar
stream — the two sides match. Keeper ticks convert that yield into
repayment on a schedule the payoff simulator can show: interest is cleared
first, the rest cuts principal, and a smaller principal means less
interest next epoch, so deleveraging accelerates instead of compounding
against you. It is also toggleable: turn self-repay off and yield
compounds or becomes claimable while the debt stays, with health-factor
protection still forced below the guard threshold.

Honest limits: self-pay is not magic and not a guaranteed payoff date.
Vault yields are targets and vary, borrow rates move and can rise above
yield, in which case erosion slows or stalls; the yield paying your debt
is yield you are not compounding, so there is an opportunity cost;
collateral is locked in vault sleeves with their own risks; liquidation
is still possible if collateral value falls hard; and on testnet the RWA
is mock and the keeper is admin-run, disclosed, with a permissionless
keeper on the roadmap.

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
