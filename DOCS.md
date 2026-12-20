# RepayFi Docs

> Deposit T-bills. Debt pays itself.

---

## 1. The problem chain

- Stellar holds about **$4.25B** in tokenized RWA, third among all networks
  - Spiko eurSAFO: about **$1.96B**
  - Franklin Templeton BENJI: about **$1.03B**
  - Ondo USDY: about **$542M**
- DeFi on the same chain: about **$141-190M**
  - The assets arrived; the DeFi layer above them did not
- The RWA sits idle
  - Of about 467M USDY on Stellar, only about 5.9M is in contracts
  - Holders earn the base fund yield, about 3.77%
  - Cash means selling; no borrow against the position
  - No liquid exit pool: Aquarius RWA pools hold about $2M each, fees near 0
- The format blocks DeFi
  - USDY, BENJI, eurSAFO are restricted: allowlist, freeze, clawback
  - Yield arrives as a rising price or NAV
  - Rising price cannot sit in a stable pool without impermanent loss
  - Lending markets must re-price it every day
- Leveraged yield on volatile collateral liquidates
  - Price falls, health factor crosses 1.0, position is sold
  - It dies exactly when markets gap
  - T-bill collateral does not gap; its yield is the most reliable cash flow on the chain
- **So RepayFi**: deposit yield-bearing RWA, borrow liquid, let yield erode the debt
  - Wrap RWA 1:1 into rebasing, $1-pegged, permissionless **reUSD**
  - Leverage the same yield without a liquidation price: **xvRWA**
  - Every piece answers one link in the chain above

---

## 2. Glossary

- **RWA**
  - Real-world asset; here tokenized T-bills and money funds
  - Mainnet: USDY, BENJI, eurSAFO. Testnet: mock mTBILL
  - Yield from governments and fund portfolios, not crypto borrowers
- **mTBILL**
  - Testnet mock T-bill, vault collateral and reUSD backing
  - Disclosed mock; mainnet backing is the last roadmap step
- **Vault**
  - Strategy that works RWA deposits in sleeves, issues a receipt
  - 6 vaults: Edge, Moderate, rwaEUR, Basket, Stable Delta, Altcoin Maxi
- **vRWA**
  - Vault receipt token; NAV rises as the vault earns
  - Redeem by burning at NAV
  - The position receipt, not the liquid token; reUSD is the liquid path
- **reUSD**
  - Pure 1:1 RWA wrapper, $1 peg
  - Yield as rebasing balance growth: index rises, balance grows, price stays $1
  - Redeem instantly to RWA minus 0.1% fee, no lockup, no minimum
  - No collateral ratio, no liquidation, no synthetic backing inside
  - Fits stable pools and lending where price-appreciating USDY cannot
- **xvRWA (2x / 3x)**
  - Unliquidable leveraged token on RWA yield
  - Optional, attached to Edge only, never the main lane
- **Self-repay**
  - Vault yield routed to debt: interest first, then principal, until zero
  - Toggleable; OFF keeps yield and debt with interest accruing
- **Liquid borrow**
  - Borrowed stablecoin lands in your wallet, spendable
  - Not locked in the vault, not a synthetic clone
  - Leverage is internal; user sees deposit, liquid amount, payoff, health factor
- **Health factor (HF)**
  - Collateral value against debt, guarded on-chain
  - Top-up guard at 1.25; liquidation below 1.0
  - HF protection forced ON below threshold, even with self-repay OFF
- **Sleeve**
  - One allocation leg inside a vault
  - Example Stable Delta: Gami 30%, sUSDe 25%, USDY 20%, PYUSD/USDC LP 20%, buffer 5%
  - Mainnet sleeve routing is roadmap; testnet is disclosed strategy design
- **Keeper**
  - Triggers accrue-and-repay ticks
  - Admin keeper today, disclosed not trustless
  - Roadmap: permissionless, paid from yield
- **Points**
  - Leaderboard tracking only, all 6 vaults
  - Excluded from APR, no token promise

---

## 3. Products in detail

### 3.1 Vaults and vRWA

- Deposit RWA, receive vRWA shares, NAV rises with vault yield
- Strategy locks at deposit; user picks the route upfront
- Target APRs, variable, none risk-free, points excluded
  - Edge: **9.73%**, max liquid borrow 50%
  - Moderate: **7.79%**, max 50%
  - rwaEUR: **6.26%**, max 50%
  - Basket: **8.11%**, max 50%
  - Stable Delta: **11.56%** at 2x internal leverage, max 50%
  - Altcoin Maxi: **8.50%** UI target, 7-11% range, max 30%, default 20%
- Every sleeve yield is named with its venue; mock or advisory sleeves disclosed

### 3.2 reUSD

- Deposit RWA 1:1, mint reUSD pegged $1
- Yield distributed as rebasing balance growth
- Redeem instantly to RWA minus 0.1% fee
- Pure wrapper
  - No CDP, no 150% collateral ratio
  - No synthetic or LP contamination inside
  - Composability lives outside
    - Soroswap pools live testnet, swaps proven
    - Blend pool created, on-ice pending backstop
    - Aquarius listing and Spectra PT/YT on the roadmap
- APY about **3.9-4.1%** variable, pure RWA sources
- Audit fix 20 Dec 2026
  - Mint rounding floor shares; ceil printed money at index >= 2
  - Dust mint reverts; regression test at index 2.0
- Disclosed risk: distribute_yield sandwich
  - Mint before distribution, redeem after, captures unearned yield
  - Mitigation (snapshot or linear vesting) is roadmap, not yet in contract
- Testnet proof: mint 100, distribute_yield 10, balance 110, redeem 11 paid 10.989

### 3.3 xvRWA

- 2x and 3x leveraged tokens on RWA yield
- Optional choice alongside liquid borrow, Edge only
- Prototype mechanism, never labelled risk-free
- Simulator yield modes: pay debt, compound, xvRWA 2x/3x, reUSD

---

## 4. How self-repayment works

1. **Deposit** RWA into a vault, receive vRWA; vault works the deposit in sleeves
2. **Borrow liquid** stablecoin to your wallet, up to the vault cap
   - Collateral keeps working; you hold spendable cash and a debt
3. **Keeper tick** accrues yield and routes it to the debt
   - Interest first, then principal
   - Debt shrinks, health factor rises
   - Self-repay OFF: yield compounds or is claimable, debt stays
4. **Payoff estimate** in the simulator
   - Vault APR minus 0.82% Blend USDC borrow rate
   - Example Edge, deposit $1000, borrow 50% ($500)
     - Yield $8.11/month, interest $0.34/month
     - Net repay $7.77/month at first, payoff month 64
   - Estimate only; APR variable, stress scenarios modelled
5. **Exit** any time
   - Repay remaining debt, redeem vRWA at NAV
   - Or let debt erode to zero and keep the full position

---

## 5. Why the leverage is unliquidable

- Ordinary leverage liquidates
  - Collateral volatile, debt fixed
  - Price falls, HF crosses 1.0, forced sale at the worst moment
- xvRWA removes both failure modes
  - Collateral is T-bill RWA: NAV rises slowly, does not gap
  - Leverage is internal, funded by a funding rate, not a margin loan
  - Token redeems at NAV; no liquidation price exists
- Losses show up as carry, not cascade
  - Funding drag (simulator models funding rising to 5%)
  - Slower NAV growth, NAV fall in stress (modelled -10%, -20%)
  - Mock NAV oracle on testnet, disclosed
- **Unliquidable is not risk-free**
  - Risk is funding and NAV, not a liquidation cascade
- Same logic protects vault borrow
  - HF guard 1.25 top-up, liquidation below 1.0
  - On collateral that does not gap like crypto

---

## 6. Architecture and disclosure

- Pooled Blend commingling; Blend interest not fully reconciled
- Alt-account bypass possible
- Vault yield sandwich, faucet Sybil, points balance-based
- Admin single-sig; apply_pnl unbounded; first set_price free within band
- Persistent TTL incomplete; allocator advisory
- Liquidation and oracle not field-tested on a truly liquidatable position
- Self-repay keeper/admin driven, not trustless yet
  - Keeper holds borrow-asset balance, preflights before accruing
- RWA is mock mTBILL; production backing path not proven
- Sleeve routing is strategy design on testnet
- Tests **26/26**; stress **240/240**, 10 wallets, 5 parallel
- Blend pool reUSD on-ice
  - Activation needs about 50,000 BLND:USDC LP backstop, not funded
  - Borrow not live
- Aquarius reUSD pool creation reverts on the asset-registry gate

---

## 7. Roadmap (not live, disclosed)

1. **reUSD composability**
   - Blend borrowing against reUSD, Aquarius listing, reUSD LP pools
   - Permissionless Spectra PT/YT fixed-rate market
2. **RWA 4pool**
   - reUSD, USDY, BENJI, eurSAFO cheap exit
   - Honest about 3.6% base yield plus fees
3. **Trustless keeper**
   - Permissionless, incentivized, replaces admin keeper
4. **Liquidation hardening**
   - Partial liquidation, auto-deleverage on stale oracle
5. **Mainnet multi-issuer backing, last**
   - Mock to live USDY, BENJI, eurSAFO, subject to issuer approval
   - Final step, not a near-term promise

- Not on the roadmap
  - Tokenized-stock yield vaults
  - Bring-your-own-vault
  - Any APY that needs emissions or hidden leverage
