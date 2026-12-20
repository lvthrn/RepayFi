# Welcome to RepayFi

> Deposit T-bills, borrow liquid, and let yield pay the debt itself.

## What is RepayFi?
RepayFi is the self-repaying layer for Stellar RWA. Deposit yield-bearing RWA into a vault, borrow liquid stablecoin to your wallet, and let vault yield erode the debt until it reaches zero. Wrap RWA into rebasing reUSD, or leverage yield with xvRWA, no liquidation price.

## Why RepayFi?
- Stellar holds about $4.25B tokenized RWA: eurSAFO ~$1.96B, BENJI ~$1.03B, USDY ~$542M
- DeFi on Stellar is about $141-190M; assets arrived, DeFi layer did not
- Of about 467M USDY only about 5.9M is in contracts; cash means selling
- Restricted, rising-price yield cannot sit in stable pools or lending
- Leveraged yield on volatile collateral liquidates; T-bill yield does not gap

## How RepayFi solves the problem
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
- Points: leaderboard only
