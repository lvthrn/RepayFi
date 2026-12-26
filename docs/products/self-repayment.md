# Self-repayment

> How vault yield erodes your debt to zero.

## What it is
- Deposit RWA, borrow liquid, yield routed to debt interest first then principal
- Toggleable; HF protection forced below threshold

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

## Self-repayment route (mindmap)

![Self-repayment route — handwritten mindmap](../assets/mindmaps/self-repayment.svg)

Example: $1,000 Edge deposit, 50% borrow, constant rates.

```text
SELF-REPAY ON                          SELF-REPAY OFF / GUARD
-------------                          ----------------------
Deposit $1,000 RWA -> vRWA             OFF: yield compounds / claimable
  collateral works in vault sleeves      debt flat, interest accrues,
  borrow $500 liquid from Blend pool     you service the loan yourself
  straight to your wallet                      |
        |                                either way:
Vault yield ~9.73% APR                 HF guard 1.25 forced:
  about $8.11/month on $1,000            top up / deleverage before
  interest 0.82% on $500 ~$0.34/month    liquidation below 1.0
        |                                      |
Keeper tick every epoch                Spread is the engine:
  interest first ($0.34, no snowball)    vault APR - borrow rate;
  then principal (~$7.77)                yield below borrow rate
        |                                = erosion stalls
Principal falls -> interest shrinks
  net repay grows, LTV falls,
  health factor improves
        |
Debt -> $0 (est. month 64 constant
  rates), collateral still yours;
  exit early: repay rest, redeem NAV
```

Honest status: testnet collateral is mock mTBILL, the loan asset is
BlendUSDC (not Circle USDC, no 1:1 cash-out), keeper is admin-run; APRs are
variable targets, none risk-free, points TBA, no guaranteed payoff date.
Liquidation is still possible if collateral falls hard.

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
