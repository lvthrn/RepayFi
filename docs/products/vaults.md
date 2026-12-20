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
- Named sleeves per vault, variable APR, points excluded, testnet disclosed
