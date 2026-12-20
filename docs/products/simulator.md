# Simulator

> Read the payoff estimate and its 11 scenarios.

## How to read it
- Pick vault, deposit amount, liquid borrow percent
- Output: monthly yield, borrow interest, net repay, payoff month, debt bars
- Yield modes: pay debt, compound, xvRWA 2x/3x, reUSD
- Horizon 12 or 36 months; bars show debt shrinking

## Main scenarios
- Base case: current APR and borrow rate
- APR drops by half: payoff stretches
- Borrow rate rises to 5%: interest eats yield
- NAV down 10% (xvRWA): leveraged NAV falls by multiple
- Exit all: repay and redeem now

## Advanced scenarios
- APR rises 50%
- Collateral down 20%: health factor stress
- xvRWA funding rises to 5%
- reUSD index reaches 2.0: rounding regression case
- reUSD redeem fee 0.1%
- Small deposit $100: fees and dust behaviour

## Limits
- Estimate only; APR and borrow rate variable
- No gas, slippage or sleeve routing delay modelled
- 3,960 combinations checked, 0 errors, still not a promise
