# xvRWA

> Leveraged RWA yield without a liquidation price.

## What it is
- 2x/3x tokens targeting Edge vault yield, optional, Edge only
- Token, not margin position: no top-up, no margin call, no liquidation price
- Prototype, mock NAV oracle disclosed, never risk-free

## xvRWA, simple (mindmap)

![xvRWA, simple — handwritten mindmap](../assets/mindmaps/xvrwa.svg)

Optional, Edge only, never the default. You hold a token at NAV, not a
margin position: no top-up, no margin call, no liquidation price.

```text
1. Deposit            2. Yield (2x / 3x)        3. Redeem at NAV
   into Edge vault  ->   leveraged Edge yield  ->   burn token, get NAV
   choose 2x or 3x       minus funding cost         losses already in NAV
```

Honest status: prototype on testnet, mock NAV oracle disclosed, no external
audit. Unliquidable is not risk-free: NAV -10% means the token falls about
30% at 3x. APR and funding are variable estimates, points TBA. If funding
exceeds vault yield, NAV shrinks even with positive APR. Worked numbers
(2x ~18.64%, 3x ~27.55% before stress) are under "Where yield comes from"
below.

## Structure
- Underlying Edge yield target 9.73% variable
- NAV = leveraged position minus funding accrued, per token
- Internal leverage sized to target multiple; funding on borrowed leg
- Mint at NAV, redeem burn at NAV

## How it works
1. Deposit Edge, choose xvRWA 2x/3x
2. Exposure sized 2x/3x NAV
3. NAV moves leverage x yield minus funding
4. Rebalance: top up after gains, cut after losses
5. Redeem at NAV any time

## Where yield comes from
- Net = leverage x APR - (leverage - 1) x funding
- 2x example: 2x9.73 - 0.82 = about 18.64%; 3x: 3x9.73 - 2x0.82 = about 27.55%
- Estimates, variable, points TBA

## Why unliquidable
- T-bill NAV does not gap; leverage inside token; rebalancing cuts exposure instead of liquidating

## Risks
- Funding drag, NAV stress -10%/-20%, rebalancing drag, oracle/contract risk
