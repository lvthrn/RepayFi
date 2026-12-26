# xvRWA

> Leveraged RWA yield without a liquidation price.

## What it is
- 2x/3x tokens targeting Edge vault yield, optional, Edge only
- Token, not margin position: no top-up, no margin call, no liquidation price
- Prototype, mock NAV oracle disclosed, never risk-free

## xvRWA route (mindmap)

![xvRWA route — handwritten mindmap](../assets/mindmaps/xvrwa.svg)

Optional, Edge only, never the default. You hold a token at NAV, not a
margin position: no top-up, no margin call, no liquidation price.

```text
2xvRWA                                 3xvRWA
------                                 ------
Deposit into Edge, choose 2x           Deposit into Edge, choose 3x
        |                                      |
Contract sizes 2x NAV exposure         Contract sizes 3x NAV exposure
  on Edge yield (target 9.73% APR,       two borrowed legs: funding
  variable)                              charged on 2x NAV
        |                                      |
NAV moves 2 x yield - funding          NAV moves 3 x yield - 2 x funding
  net = lev x APR - (lev-1) x funding    example: 3x9.73 - 2x0.82
  example: 2x9.73 - 0.82 = ~18.64%         = ~27.55% before stress
        |                                      |
Rebalance: top up after gains,         Rebalance cuts after losses
  cut exposure after losses              lock them in; NAV -10% means
  instead of liquidating you             token falls about 30%
        |                                      |
Redeem at NAV any time; losses         Redeem at NAV any time;
  already sit in NAV                     unliquidable is not risk-free
```

Honest status: prototype on testnet, mock NAV oracle disclosed, no external
audit. APR and funding are variable estimates, points TBA. If funding
exceeds vault yield, NAV shrinks even with positive APR.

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
