# RepayFi Docs

Deposit T-bills. Debt pays itself.

## The problem chain, and why RepayFi exists

1. Stellar is an RWA chain. About $4.25B in tokenized real-world assets sits
   on Stellar, third among all networks: Spiko eurSAFO about $1.96B, Franklin
   Templeton BENJI about $1.03B, Ondo USDY about $542M. DeFi on the same chain
   is about $141-190M. The assets arrived; the DeFi layer above them did not.
2. The RWA sits idle. Of about 467M USDY on Stellar, only about 5.9M is in
   contracts; the rest sits in wallets earning the base fund yield, about
   3.77%. Holders who need cash must sell. There is no borrow against the
   position, no liquid exit pool (Aquarius RWA pools hold about $2M each and
   earn close to nothing in fees), and no composability.
3. The format blocks DeFi. USDY, BENJI and eurSAFO are restricted assets:
   allowlists, issuer freeze and clawback. Their yield arrives as a rising
   price or NAV, which cannot sit in a stable pool against a $1 coin without
   impermanent loss, and which lending markets must re-price every day.
4. Borrowing against crypto collateral liquidates. Leveraged yield on
   volatile collateral carries a liquidation price, and the position dies
   exactly when markets gap. T-bill collateral does not gap; its yield is
   the most boring, most reliable cash flow on the chain. Nothing on Stellar
   turns that cash flow into debt repayment.
5. So the concept: deposit yield-bearing RWA, borrow liquid stablecoin to
   your wallet, and let the vault's yield erode the debt — interest first,
   then principal — until it reaches zero. Wrap the RWA 1:1 into a rebasing,
   $1-pegged, permissionless dollar (reUSD) so the position can also move:
   LP, collateral, fixed-rate markets. Leverage the same yield without a
   liquidation price (xvRWA). Every piece answers one link in the chain
   above; nothing is decoration.

## Glossary

- **RWA** — real-world asset. Here: tokenized T-bills and money funds
  (USDY, BENJI, eurSAFO on mainnet; mock mTBILL on testnet). Yield comes
  from governments and fund portfolios, not from crypto borrowers, so it
  holds up when on-chain volume falls.
- **mTBILL** — the testnet mock T-bill used as vault collateral and reUSD
  backing. Disclosed mock; mainnet backing is the last roadmap step.
- **Vault** — a strategy that takes RWA deposits, puts them to work in
  sleeves (lending, LP, RWA, synthetic dollar), and issues a receipt.
  Six vaults: Edge, Moderate, rwaEUR, Basket, Stable Delta, Altcoin Maxi.
- **vRWA** — the vault receipt token. Its NAV rises as the vault earns.
  Redeemable by burning at NAV. vRWA is the position receipt, not the
  liquid token; reUSD is the separate liquid path.
- **reUSD** — a pure 1:1 RWA wrapper. Deposit RWA, mint reUSD at a $1 peg.
  Yield arrives as rebasing balance growth: the index rises, your balance
  grows, the price stays $1. Redeem instantly to RWA minus 0.1% fee. No
  collateral ratio, no liquidation, no synthetic backing inside. Because
  the price never moves, reUSD can sit in stable pools and lending markets
  where price-appreciating USDY cannot.
- **xvRWA (2x / 3x)** — an unliquidable leveraged token on RWA yield,
  attached to the Edge vault as an optional choice, never the main lane.
  See "Why the leverage is unliquidable" below.
- **Self-repay** — the vault yield is routed to the user's debt instead of
  compounding in the vault: interest first, then principal, until the debt
  is zero. Toggleable; with self-repay OFF the debt stays and interest
  accrues while the user keeps the yield.
- **Liquid borrow** — the borrowed stablecoin lands in the user's wallet,
  spendable. It is not locked in the vault and not a synthetic clone.
  Leverage is an internal vault engine; the user sees deposit, liquid
  borrow amount, payoff estimate and health factor.
- **Health factor (HF)** — collateral value against debt, guarded on-chain.
  Top-up guard at HF 1.25; liquidation below 1.0. HF protection is forced
  ON below threshold even if the user toggled self-repay off.
- **Sleeve** — one allocation leg inside a vault (for example Stable Delta:
  Gami earnUSDC 30%, sUSDe 25%, USDY 20%, PYUSD/USDC LP 20%, buffer 5%).
  Sleeve routing on mainnet is roadmap; testnet sleeves are disclosed
  strategy design with mock RWA.
- **Keeper** — the actor that triggers accrue-and-repay ticks. Today an
  admin keeper funded on testnet, disclosed as not trustless. Roadmap:
  permissionless keeper paid from yield.
- **Points** — leaderboard tracking only, across all 6 vaults. Excluded
  from APR, no token promise.

## The products in detail

### Vaults and vRWA
Deposit RWA into a vault, receive vRWA receipt shares whose NAV rises with
vault yield. Strategy locks at deposit; the user picks the route upfront.
Target APRs, all variable, none risk-free, points excluded: Edge 9.73%
(max liquid borrow 50%), Moderate 7.79% (50%), rwaEUR 6.26% (50%), Basket
8.11% (50%), Stable Delta 11.56% at 2x internal leverage (50%), Altcoin
Maxi 8.50% UI target, 7-11% estimated range (max borrow 30%, default 20%).
Credible APR sources are a selling requirement: every sleeve yield is named
with its venue, and mock or advisory sleeves are disclosed as such.

### reUSD
Deposit RWA 1:1, mint reUSD pegged $1. Yield is distributed as rebasing
balance growth (index rises, price stays $1). Redeem instantly to RWA minus
0.1% fee, no lockup, no minimum. Pure wrapper: no CDP, no 150% collateral
ratio, no synthetic or LP contamination inside; composability lives outside
— Soroswap pools (live testnet, swaps proven), a Blend pool created and
on-ice pending backstop, Aquarius listing and Spectra PT/YT fixed-rate
markets on the roadmap. APY about 3.9-4.1% variable from pure RWA sources.
Audit fix 20 Dec 2026: mint rounding floor shares (ceil printed money at
index >= 2), dust mint reverts, regression test at index 2.0. Disclosed
risk: distribute_yield sandwich — minting before a keeper distribution and
redeeming after captures unearned yield; mitigation (snapshot or linear
index vesting) is roadmap, not yet in contract. Testnet proof: mint 100,
distribute_yield 10, balance 110, redeem 11 paid 10.989.

### xvRWA
2x and 3x leveraged tokens on RWA yield, optional and attached to Edge only.
The user chooses xvRWA instead of, or alongside, liquid borrow; it is a
prototype mechanism, never labelled risk-free. Yield modes in the simulator:
pay debt, compound, xvRWA 2x/3x, reUSD.

## How self-repayment works

1. Deposit RWA into a vault; receive vRWA. The vault puts the deposit to
   work in its sleeves.
2. Borrow liquid stablecoin to your wallet, up to the vault cap (50%, or
   30% on Altcoin Maxi). The collateral keeps working; you hold spendable
   cash and a debt.
3. Each keeper tick accrues vault yield and routes it to the debt: interest
   first, then principal. Debt shrinks, HF rises. With self-repay OFF, yield
   compounds or is claimable and the debt stays with interest accruing.
4. Payoff estimate in the simulator: vault APR minus the 0.82% Blend USDC
   borrow rate, monthly yield, interest, net repay, debt bars. Example:
   Edge, deposit $1000, borrow 50% ($500): yield $8.11/month, interest
   $0.34/month, net repay $7.77/month at first, estimated payoff month 64.
   Estimate only; APR is variable and scenarios (APR halves, borrow rate
   5%, NAV -10%, exit all) are modelled in the simulator.
5. Exit any time by repaying the remaining debt and redeeming vRWA at NAV,
   or let the debt erode to zero and keep the full position.

## Why the leverage is unliquidable

Ordinary leveraged positions liquidate because collateral is volatile and
debt is fixed: price falls, HF crosses 1.0, the position is sold. xvRWA
removes both failure modes. The collateral is T-bill RWA whose NAV rises
slowly and does not gap; the leverage is internal to the token, funded by a
funding rate rather than a margin loan with a liquidation price; and the
token redeems at NAV, so losses show up as slower NAV growth or a funding
drag, never as a forced sale at the worst moment. The cost is honest:
funding can eat the yield (simulator models funding rising to 5%), NAV can
fall in stress (modelled -10% and -20%), and the mock NAV oracle on testnet
is disclosed. Unliquidable does not mean risk-free; it means the risk is
carry and NAV, not a liquidation cascade. The same logic protects the
vault borrow: HF guard 1.25 top-up, liquidation below 1.0, on collateral
that does not gap like crypto.

## Architecture and disclosure

Pooled Blend commingling, Blend interest not fully reconciled, alt-account
bypass possible. Vault yield sandwich, faucet Sybil, points balance-based.
Admin single-sig, apply_pnl unbounded, first set_price free within an
absolute band. Persistent TTL incomplete, allocator advisory. Liquidation
and oracle paths not field-tested on a truly liquidatable position.
Self-repay is keeper/admin driven, not trustless yet; the keeper holds
borrow-asset balance (admin borrowed 20 BlendUSDC against 500 XLM on Blend
TestnetV2) and preflights before accruing. RWA is mock mTBILL; production
backing path not proven. Sleeve routing to Gami, sUSDe, USDY, Aquarius LP
and xSolvBTC is strategy design on testnet. Tests 26/26 (allocator 3,
leveraged token 6, margin 1, mock 1, vault 8, reUSD 7); stress 240/240
steps, 10 wallets, 5 parallel. Blend pool reUSD is on-ice: activation needs
about 50,000 BLND:USDC LP backstop, not funded on testnet, borrow not live.
Aquarius pool creation for reUSD reverts on the asset-registry gate.

## Roadmap (not live, disclosed)

In order: (1) reUSD composability — Blend borrowing against reUSD, Aquarius
listing, reUSD LP pools, permissionless Spectra PT/YT fixed-rate market.
(2) RWA 4pool reUSD/USDY/BENJI/eurSAFO, honest about 3.6% base yield plus
fees. (3) Trustless keeper. (4) Liquidation hardening. (5) Mainnet
multi-issuer backing, last, subject to issuer approval. Full text in
README.md.
