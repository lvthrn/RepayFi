# RepayFi

<img src="docs/assets/logo.png" alt="RepayFi logo" width="72">

**Live demo:** https://repayfi.infinityfree.io/ (Stellar testnet, mock RWA)
**Docs:** [DOCS.md](DOCS.md) · **Evidence:** [STRESS-TEST.md](STRESS-TEST.md),
[tx ledger](docs/evidence/TX_LEDGER.txt) · **Run locally:** [docs/run-locally.md](docs/run-locally.md)

Deposit RWA T-bill, get vRWA vault shares, yield pays borrow principal itself.
Deposit RWA 1:1, mint reUSD pegged $1, rebasing T-bill yield, the liquid token for LP and external collateral.
Toggle self-repayment ON/OFF. Margin account health factor, PT Spectra loop, LP stable Aquarius.
Points: TBA, excluded from APR, no token promise. Mock RWA on testnet, production path deJTRSY/YLDS wrapper.

## Vaults (target APR, variable)

| Vault | Target APR | Max liquid borrow |
| --- | ---: | ---: |
| rwaUSD Edge | 9.73% | 50% |
| rwaUSD Moderate | 7.79% | 50% |
| rwaEUR | 6.26% | 50% |
| Basket | 8.11% | 50% |
| Stable Delta | 11.56% | 50% |
| Altcoin Maxi | 8.50% (7-11% variable) | 30%, default 20% |

Sleeve mix and yield sources per vault: [docs/products/vaults.md](docs/products/vaults.md).
APR is a target from live rates, not a guarantee; points are TBA and excluded.

## Repo map

- `contracts/` — Soroban contracts: `vault`, `margin` (health factor +
  self-repayment), `wrapped_rwa` (reUSD), `leveraged_token` (xvRWA),
  `allocator`, `mock_rwa` (testnet mTBILL faucet)
- `frontend/index.html` — single-file demo app + docs site (the live demo)
- `docs/` — product docs, roadmap, security disclosure, mindmaps
- `docs/evidence/` — audit notes, Blend test log, tx ledger, stress journal,
  original blueprint and setup notes
- `stress-tests/` — per-round stress reports and raw log
- `scripts/auto_earn.mjs` — hourly auto-earn keeper tick (admin-run, disclosed)
- `SUBMISSION.txt` — paste-ready submission text · `CHANGELOG.txt` — feature log

## Run it

```bash
cargo test            # 26/26 unit tests
stellar contract build
```

Open `frontend/index.html` in a browser, or use the live demo above.
Wallet: Freighter (now Varial) on Stellar Testnet — connect, fund via
Friendbot, mint mock mTBILL from the faucet, deposit into a vault.
Details: [docs/run-locally.md](docs/run-locally.md).

## About RepayFi

DeFi is not simple, and pretending otherwise helps no one.

RepayFi takes the hardest part of borrowing against T-bills — watching the
loan, timing repayments, keeping the health factor safe — and lets vault
yield do that work automatically. What remains is still crypto: a wallet to
connect, a network to get right, collateral and health factor to understand,
and liquidation that is real if a position is left to rot. On top of that sit
the pieces that make RepayFi more than a borrow button: six vaults with
different sleeves, self-repaying debt, reUSD as the liquid $1 form of RWA
yield, and optional xvRWA leveraged yield. Each is explained in the docs
before you deposit, including what is mock, admin-run, or not live yet. If a
number here ever looks too clean, the disclosure pages say why.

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
you must remember to service.

![Borrowing, two ways — handwritten mindmap](docs/assets/mindmaps/borrowing-two-ways.svg)

Handwritten mindmaps for every vault, reUSD, xvRWA and the self-repayment
route live in [`docs/assets/mindmaps/`](docs/assets/mindmaps/) and are
embedded in the product docs under [`docs/products/`](docs/products/).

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

Built for Stellar Hacks: Full Orbit (deadline 29 Dec 2026 20:00 UTC).
See `docs/evidence/BLUEPRINT.txt` for product, numbers, risks and the 10-day plan,
and `docs/evidence/SETUP.txt` for day-1 verification status.

## Status (27 Dec 2026, submission-ready polish)

Deployed on Stellar testnet (see contract IDs below) with a wallet
frontend (Freighter, now Varial): connect wallet, mint mock mTBILL from the public faucet, deposit
into any of the 6 vaults.
26/26 unit tests pass (vault 8, margin 1, mock_rwa 1, wrapped_rwa/reUSD 7, allocator 3, leveraged_token/xvRWA 6) on soroban-sdk 30.
`stellar contract build` (CLI 30.0.1) succeeds. reUSD is a pure RWA T-bill wrapper 1:1: deposit RWA, mint reUSD peg $1, yield rebasing balance growth, redeem instant to RWA minus 0.1% fee, no collateral ratio, no liquidation. Not a wrap of vRWA.

### contracts/vault
Mock-RWA vault accounting: `deposit` mints shares at current NAV
(first deposit 1:1), `withdraw` burns shares at NAV, `nav` reports
NAV per share scaled by 10,000,000, `balance` / `points` /
`total_assets` / `total_shares` are views. Shares are a SEP-41 token
(`vRWA`, 7 decimals): `transfer`, `approve` / `allowance` with ledger
expiry, `transfer_from`, `burn` / `burn_from` (burn destroys shares
without redeeming assets, raising NAV for remaining holders; redeeming
is `withdraw`). vRWA is the vault receipt, not the liquid token; the liquid path is the
separate reUSD stablecoin below. `accrue_yield` is admin-only and pulls
real asset from the admin, so NAV cannot rise unbacked. The constructor
sets admin and the SEP-41 RWA asset atomically; `deposit` pulls asset user->vault and `withdraw` sends
asset vault->user via token client, proven by integration test against
contracts/mock_rwa (mTBILL SEP-41, admin mint, testnet demo only).

### contracts/margin
Health-factor margin position + self-repayment:
Leverage is capped at 4x. `health_factor` uses a per-asset liquidation
factor (XLM 75%, mTBILL RWA 95%, default 90%), scaled by 10,000,000,
liquidation line at 1.0. `set_self_repay` toggles whether
`repay_from_yield` routes yield into debt repayment (OFF = yield
accumulates, borrow fee runs). Cross-contract Blend borrow is deployed
and tested on testnet: `open_or_topup` supplies collateral to the Blend
TestnetV2 pool and borrows BlendUSDC in one flow, `repay_blend` repays
debt while collateral stays in Blend, `reborrow_blend` borrows again
against the freed margin, and `withdraw_collateral` is a separate exit.
Partial liquidation is tested on-chain: at HF 0.469 a liquidator repaid
1 USDC, received 1.05 XLM (5% discount), debt fell 7.0023 to 6.0023 and
the position stayed alive. Blend testnet has no mTBILL reserve, so margin
collateral on testnet is XLM (factor 75%) with borrow capped at 70% of
collateral value; the 95% RWA factor is set for when an RWA reserve exists.
`apply_pnl` is admin/oracle-only.

## Why BlendUSDC on testnet, not USDC

The liquid borrow comes from the Blend lending pool, not from the vault:
the vault holds your RWA collateral and earns, the pool lends against it.
On Blend's Stellar testnet pool (TestnetV2) the dollar reserve asset is
BlendUSDC, priced at $1 in the pool oracle. It is a testnet token, not
Circle USDC: it has no issuer redemption, cannot be cashed out 1:1 for
real USDC or dollars, and is only useful inside testnet (repay the loan,
supply it back to the pool). We label it BlendUSDC everywhere instead of
calling it USDC so nobody mistakes demo funds for real stablecoins. On
mainnet the plan is to borrow direct USDC from a Blend mainnet pool, so
the liquid borrow is real, spendable USDC; that is roadmap, not live.

Borrow is stablecoin-only by design. Self-repayment needs a predictable
debt: vault yield is a slow, steady dollar stream, so it can erode a
dollar-denominated loan on a schedule the payoff simulator can show.
Borrowing a volatile alt (XLM, BTC, SOL) would make the debt itself move
with the market: a price rally grows what you owe faster than T-bill
yield can repay it, health factor swings with the borrowed asset, and
the payoff date stops meaning anything. Alt-asset borrow is a possible
roadmap option for users who want that exposure, with its own caps and
risk disclosure; it is not live and not part of the self-repay promise.
The same isolated-market design extends to yield-bearing tokens and
tokenized stocks: yield-bearing RWA as collateral borrowing stablecoin
(closest to today, self-repayment can still apply), borrowing a
yield-bearing token whose index makes the debt grow, alt borrow
(XLM/BTC/SOL) outside the self-repay promise, and tokenized stocks or
ETFs as collateral or borrow asset last, because market hours, price
gaps, corporate actions, issuer controls and KYC limits make them the
hardest to liquidate safely. Each market is segregated from the core
vaults, with its own caps, health-factor buffer, oracle and liquidation
path. Full design and prerequisites: `docs/resources/roadmap.md`. Roadmap,
not live.

## Honest limitations

- Mock RWA on testnet: real Stellar RWA (YLDS, deJTRSY) is allowlisted,
  so the demo cannot hold the real asset. Production path is a wrapper
  over a freely transferable RWA token.
- Spectra PT (sw-deJTRSY, fixed 3.17%) and Aquarius stable LP rewards
  are mainnet venues; testnet equivalents are unverified, so the demo
  mocks PT/LP legs until a testnet venue is proven on-chain.
- Blend testnet pool was re-verified alive after the testnet reset and
  cross-contract borrow/repay/re-borrow are tested on-chain (see docs/evidence/BLEND_TEST.txt).
  Sleeve execution is partial: `deploy_sleeve` supplies BlendUSDC to Blend
  (9,254,868 bTokens recorded); PT/LP/EURC sleeves remain allocator
  weights with mock/disclosed testnet legs, and keeper yield is admin-backed.
- Points: TBA, excluded from APR. No token, no airdrop promise.
- APR figures in the blueprint are targets from live rates on
  19 Dec 2026, not guarantees; borrow rates can rise above yield.

## Testnet deployment (current)
Throwaway Friendbot identity GD22NLRFQKQIAE2Q3QNH7C37AQVLBSPUV443QQEHCQAAUADDEYKMGHUV
- rwaUSD Edge vault CAJPOYZDHNRV4UAYNGFVEPLVXYDALGEADJHRWG26VPMGKXA23SWNX2RR
- rwaUSD Moderate vault CDPDIQ6TRTHSSTUQQMFFLBCPWM5QOUGBTXWGYUNIDCCAXAHVFYL2U24Y
- rwaEUR vault CDOK35UFWHKM5OW6QXCSMA7UZLVX2TPAT5KXGGQUJ2J4UYCUT2PSD73A
- Basket vault CDTF5IKF3Z6FW4YQX76RJYEZFDGKAJH6DUE5QZ6QDSXSQGBIJONZPB5R
- margin CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K
- mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4 (public faucet_mint, cap 10,000 mTBILL/call)
- wrapped_rwa (reUSD pure 1:1 rebasing wrapper) CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V
- allocator CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD
- Stable Delta vault CCG5FKNIHOKGGPFXKCQIM3XTN25PXDMXDECQRQZULJBF6YPSE5UIHYWB
- Altcoin Maxi vault CDXMHETRERYSAKDXP5A4MW3GJRTUFNQ7XETK32D7JJGQL6JZLSJVVPWD
- 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK
- 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR
- Soroswap pool reUSD/XLM CD32HYJEJ3EJLSU4S4K6LIPIJ5E5TQ4POHUSKI4Q3POPOKJXCDNEGXSO
- Soroswap pool reUSD/USDC CCU5GN7S2L3IPOGQSW73BWS4423T5QGXXPUJYJITPIHLNUIW4ZACPZS6
Verified live flow: faucet mint 1,000 mTBILL; deposit into the 6 vaults
for vRWA shares, withdraw returns mTBILL at NAV; reUSD is 1:1 pure
rebasing (deposit 100 mTBILL -> mint 100 reUSD peg $1, distribute_yield
10 -> balance 110, redeem 11 -> 10.989 mTBILL after 0.1% fee; no
collateral ratio, no HF, no liquidation on reUSD itself);
repay-keep-collateral, re-borrow, per-asset factors and partial
liquidation tested on-chain; allocator Edge cap 4x. Margin HF guard is
1.25 in code (open/topup/reborrow/withdraw/claim), liquidation below 1.0.
Judges: Freighter/Varial on Testnet, fund via Friendbot, mint from faucet, deposit. Live demo: https://repayfi.infinityfree.io/
Stable Delta vault CCG5FKNIHOKGGPFXKCQIM3XTN25PXDMXDECQRQZULJBF6YPSE5UIHYWB target 11.56% at 2x internal leverage, sleeves core RWA Gami earnUSDC PYUSD/USDC LP Blend buffer, curator risk disclosed.
Re-audit 19 Dec 2026, all 5 contracts then deployed (historical; 6 contract types now including leveraged_token/xvRWA); fixes deployed to testnet and pushed to the private repo the same day.
CRITICAL fixed: vault accrue_yield was public unbacked NAV inflation -> admin-only and pulls real asset. Vault deposit without asset minted unbacked shares -> constructor sets admin+asset atomically, deposit always pulls SEP-41. Initialize front-running all contracts -> __constructor.
HIGH fixed: margin apply_pnl public mark manipulation -> admin/oracle only. repay_from_yield fake yield by user -> keeper/admin only. Leverage cap 8x vs web 4x -> 4x margin+allocator Edge/Degen. Points deposit-withdraw loop farming -> points = current share balance. First-deposit share inflation -> virtual offset 1000.
MEDIUM fixed: faucet repeat mint -> 10000 cap + 17280 ledger cooldown per address. Allocator APR inputs unbounded -> range check. Withdraw zero payout burning shares -> assert amount>0. Liquidate unauthenticated -> liquidator auth.
Residual disclosed: margin collateral on testnet is XLM because Blend testnet has no mTBILL reserve; allocator PT/LP/EURC sleeves are weights with mock/disclosed legs (Blend sleeve supply is live); mock RWA faucet testnet only; reUSD NAV admin fallback until issuer SEP-40 feed lists; admin keys single-sig testnet; persistent storage TTL extension before mainnet; SEP-41 allowance/burn semantics standard.
Tests 24/24 pass at that historical point; current total 26/26 (see below).

## Known limitations (honest disclosure)
- Virtual offset leaves a small residual (about 50 stroops in the burn test) trapped in the vault; NAV, deposit and withdraw use the same offset formula.
- Persistent TTL is extended for vault balances on deposit and instance storage via extend_ttl; other persistent entries are not extended at all; extend_ttl only extends instance storage.
- Pooled Blend account, points are balance-based, allocator guards are advisory views.

Payoff simulator: Deposit page sliders for deposit amount and borrow percent (Altcoin Maxi cap 30% default 20%, others cap 50%), vault APR minus 0.82% Blend USDC borrow rate, monthly yield, borrow interest, net repay, estimated payoff month and debt bars. Self-repay OFF shows debt staying with interest accruing. Estimate only, APR variable. Example Edge deposit 1000 borrow 50%: yield $8.11/month, interest $0.34/month, net repay $7.77/month at first, estimated payoff month 64.
Demo note: margin prices set XLM $0.12139, BlendUSDC $1, open 2x HF 1.80 field-tested. BlendUSDC trustline required before claim_proceeds/repay_blend (error 13 without).

Architecture disclosure: pooled Blend commingled, Blend interest not reconciled, alt-account bypass possible. Vault yield sandwich, faucet Sybil, points balance-based. Admin single-sig, apply_pnl unbounded, first set_price free within absolute band. Persistent TTL incomplete, allocator advisory. Liquidation and admin/oracle not field-tested on a truly liquidatable position. Self-repay is keeper/admin driven, not trustless yet. RWA is mock mTBILL; production deJTRSY/YLDS path not proven. Tests: 26 total (allocator 3, leveraged_token 6, margin 1, mock 1, vault 8, reUSD 7); new guard functions verified on-chain, not all unit-tested.

## Update 20 Dec 2026 — liquid borrow, Stable Delta kept composition, Altcoin Maxi

- Concept: deposit RWA collateral, borrow stablecoin liquid to wallet, vault yield pays interest then principal. Leverage is internal vault engine, not a user slider. Strategy locks at deposit; users pick vault and toggles upfront, then withdraw, toggle profit-taking, or close. No manual sleeve intervention.
- Stable Delta kept composition: Gami earnUSDC 30% at 10.00%, Ethena sUSDe 25% at 5.02% (live on Stellar since 19 Nov 2026 via Stargate, delta-neutral funding plus staking, funding can go negative), Ondo USDY 20% at 3.81% (non-US only, small redeem slow), PYUSD/USDC Aquarius LP 20% at 6.04%, buffer 5%. Blended 6.19% unlevered, about 11.56% at 2x internal leverage borrow 0.82%. Max liquid borrow 50%.
- Altcoin Maxi vault testnet CDXMHETRERYSAKDXP5A4MW3GJRTUFNQ7XETK32D7JJGQL6JZLSJVVPWD (deploy tx 9f67866ea3c294e52e18d3fa4a7c5e0c25c47c7d44f40b13a19b10f8ff443524): XLM/USDC LP 35% at 7.54%, xSolvBTC/SolvBTC 25% at 5.68%, XLM/AQUA LP 15% small-pool cap, USDY anchor 20%, buffer 5%. UI target 8.50% APR, estimated range 7-11% variable plus altcoin price gains. Max liquid borrow 30%, default 20%.
- No native LST or LRT on Stellar (not proof of stake). xSolvBTC, sUSDe, USDY already live on Stellar are used as-is; bridge operations are not RepayFi's, issuer and bridge risk disclosed.
- Auto-rebalance: profit-taking on altcoin rises is optional per user; off means gains ride untouched. HF below threshold forces auto-deleverage regardless of toggles. AQUA rewards auto-sell to XLM/USDC each epoch with slippage guard.
- Disclosure: sleeve routing to Gami, sUSDe, USDY, Aquarius LP and xSolvBTC is strategy design on testnet with mock RWA; live mainnet routing, allocator enforcement and keeper execution remain roadmap, not claimed live.

## xvRWA leveraged token (20 Dec 2026, testnet deployed)
Unliquidable leveraged token on vRWA: no lending, no liquidation, leveraged + funding positions, auto-rebalance, redeem at NAV. 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR, funding 0.82% annual, funding seeded 400 mTBILL per pool. Proven on-chain: deposit 100 into 3xvRWA, NAV +10%, price 1.30, redeem 130. Mock NAV oracle admin-set on testnet, disclosed. Yield modes: pay debt / compound / convert xvRWA / paid as reUSD. Not risk free.

## Audit fix round (20 Dec 2026, external audit)
xvRWA: leveraged deposit capped by funding backing (leveraged <= funding/(leverage-1)), funding redeem locked to excess above backing, redeem min_out, admin NAV 24h cooldown + max 5% move (reUSD pattern), funding fee single transfer (drag = credit exactly), LevPrice 1% floor + epoch reset, funding accrual does not advance ledger on zero drag. Margin: open_or_topup topup branch HF 1.25 guard on combined position. Redeployed: 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR, margin CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K. Verified on-chain: over-ratio leveraged deposit rejected. Tests 23/23.

## Audit fix round 2 (20 Dec 2026)
N-01 funding excess formula fixed: excess = max(0, fund_claim - backing), inception excess 0 verified on-chain. N-02 constructor stamps LastNavSet, first NAV set obeys 24h cooldown + 5% band, immediate pump rejected on-chain. Deposit at LevPrice floor closed. Residual disclosed: solvency is snapshot-only, NAV +5% makes claims exceed pool until funding tops up or leveraged redeems at cap with min_out protection; reset_epoch permissionless at floor, redeem before reset. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 24/24.

## Audit fix round 3 (20 Dec 2026)
Solvency cap in rebalance: lev_claim + fund_claim never exceeds pool, leveraged price scaled to what pool can pay. Reset epoch 24h grace after floor, holders redeem at floor first. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 26/26.

## Audit fix round 4 (20 Dec 2026)
Residual funding claim: fund_claim = pool - lev_claim, leveraged gains paid by funding side shrinking, total claims equal pool exactly. Upside payable again, unit test NAV +5% twice, 3x price about 1.30, redeem about 130 on 100. Demo seed overfunded funding 400 per pool. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 26/26.

## Audit fix round 5 (20 Dec 2026)
Funding redeem burns shares proportional to payout, backing keeps an owner. Deposit funding at fund_price 0 mints at par, top-up works when pool needs it most. Seed 400 synced. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 26/26.

## Audit fix round 6 (20 Dec 2026)
Fund price 0 resets old fund shares via fund epoch, top-up not diluted to wiped-out funders. Funding burn ceil division. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 26/26.

## Audit fix round 7 (20 Dec 2026)
Fund epoch reset 24h grace at zero price, old funders keep recovery option, no 1-stroop epoch grab. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 26/26.

## Audit fix round 8 (20 Dec 2026)
stamp_fund_zero() permissionless non-reverting starts fund-zero grace clock; call rebalance() or stamp_fund_zero() before deposit_funding at fund_price 0. Funding deposits freeze 24h during grace, disclosed. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 26/26.

## Field test (20 Dec 2026, external, 115 on-chain steps (stress v28))
All public features pass: faucet, vault, reUSD mint/redeem, margin open 2x HF 1.80 claim reborrow withdraw, allocator, xvRWA 2x/3x deposit redeem stamp. Edge cases rejected correctly.

## UX fix (20 Dec 2026)
repay_blend clear error on insufficient BlendUSDC/trustline. UI asks for the BlendUSDC trustline only at deposit time when borrowing above 0%, never on wallet connect. Margin redeployed CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K, prices set XLM $0.12139 BlendUSDC $1. Tests 26/26.

## reUSD pure wrapper update (20 Dec 2026)
reUSD redesigned from CDP 150% to pure RWA T-bill wrapper 1:1: deposit RWA, mint reUSD peg $1, yield distributed as rebasing balance growth (index rises, price stays $1), redeem instant to RWA minus 0.1% fee. No collateral ratio, no liquidation, no synthetic backing. New contract CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V. Historical proof on the superseded pre-rename contract: mint 901, distribute_yield 34.3, balance 935.30, redeem 35.3 paid 35.2647. Current reUSD proof: mint 100, distribute_yield 10, balance 110, redeem 11 paid 10.989 (tx in docs/evidence/TX_LEDGER.txt). Superseded Soroswap pair CDUEXDMLK6IGAS5SR6IDAKZJ4LQEUAP43TPRJ65SQLXBIGATJWL42H4L and superseded Blend pool CDCETYOH36A7N74HTVEIFNZQ3QHKTL5NQAFGLAGIFVH6JDPC3DZA56EW are historical only; current pools are listed in the deployment section above. Testnet backing mock mTBILL, yield keeper/admin driven, disclosed. Tests 26/26. Vaults, xvRWA, margin untouched.
Oracle update: own SEP-40 mock oracle CC4NZBZTNRZFQCKOB5SSMSJJWIPEVLPNA6CBL4Q6RF2WIT24OS5YVPZG deployed, reUSD pure and BlendUSDC priced $1.00 (10000000, 7 decimals), lastprice verified. Blend pool for the superseded pre-rename token CBEQCUSZ3RV6URDHH6VGTNUI7ONEBHBB4PMYCDUNLJ6H3RJZADJF6MN5 (superseded, historical) was deployed with that oracle, reserves index0 c_factor 85% and BlendUSDC index1 set, emissions config set, status 4 on-ice; Blend pool reUSD current CCDTLWTNBK7R4JJIWHYAMNKNOD3MV2QTWIVRNOVMOWHNXH7ISTGEUAZX deployed 20 Dec 2026 via factory, own oracle, reserves reUSD index0 c_factor 85% l_factor 90% and BlendUSDC index1 c/l 95%, emissions 50/50 set, status 6 on-ice: supply and borrow simulation rejected Contract #1206, update_status #1204, activation needs backstop threshold about 50,000 BLND:USDC LP tokens, testnet backstop not funded, borrow not live. Shared Blend mock oracle untouched.
Other platforms: current Soroswap pools reUSD/XLM CD32HYJEJ3EJLSU4S4K6LIPIJ5E5TQ4POHUSKI4Q3POPOKJXCDNEGXSO and reUSD/USDC CCU5GN7S2L3IPOGQSW73BWS4423T5QGXXPUJYJITPIHLNUIW4ZACPZS6, swaps proven (see docs/evidence/TX_LEDGER.txt). Superseded pair CDCQEYJPMALDI7QKSU4FNWFJCRYUC32BJ3ZLNBMGVZ5OMTOU35SVHBDZ is historical only. Aquarius testnet router CBCFTQSPDBAIZ6R6PJQKSQWKNKWH2QIV3I4J72SHWBIK3ADRRAM5A6GD init_standard_pool and init_stableswap_pool for reUSD pairs revert Contract #13 (asset registry gate), pool not created there.
- Auto-earn keeper liquidity (20 Dec 2026): repay_from_yield pulls BlendUSDC from the admin/keeper account, so the keeper must hold borrow-asset balance; admin funded it by borrowing 20 BlendUSDC against 500 XLM collateral on Blend TestnetV2. Keeper preflights that balance and aborts before accruing if short. Disclosed: keeper-funded testnet liquidity, not trustless yield conversion yet.

reUSD audit fix 20 Dec 2026: mint rounding changed from ceil to floor shares (ceil printed money at index >= 2: 1 stroop minted 1 share worth 2 balance), dust mint reverts, regression test at index 2.0, tests 26/26. Redeployed reUSD CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V, mint/yield/redeem proven on-chain, tx hashes in docs/evidence/TX_LEDGER.txt. Disclosure: distribute_yield sandwich risk — mint before a keeper distribution and redeem after captures yield not earned over the holding period and dilutes existing holders; keeper/admin timing risk on testnet, not yet mitigated in contract. Roadmap mitigation: small scheduled distributions, holder snapshot before distribution, or linear index vesting per ledger. Not trustless.

## Roadmap (not live, disclosed)
Stellar holds about $4.25B in tokenized real-world assets, third among all networks, and most of it sits idle: Spiko eurSAFO about $1.96B, Franklin Templeton BENJI about $1.03B, Ondo USDY about $542M. Holders earn the base fund yield and can do little else; cash means selling, there is no liquid exit pool and no borrow against the position. RepayFi is the layer that makes idle Stellar RWA productive without selling it: deposit, borrow liquid, let yield erode the debt. reUSD wraps RWA 1:1 into a rebasing, $1-pegged, permissionless dollar whose balance grows while its price stays fixed, the format pools and lending markets can use; price-appreciating RWA cannot sit in a stable pool without impermanent loss, rebasing reUSD can. Next steps, in order: (1) reUSD composability activation — Blend borrowing against reUSD, Aquarius listing, reUSD LP pools, and permissionless yield markets: Spectra is live on Stellar mainnet since September 2026 and anyone can create a PT/YT market for a yield-bearing asset, so fixed-rate T-bill yield on reUSD needs no one's permission. (2) RWA 4pool liquidity — a Curve-style pool of reUSD, USDY, BENJI and eurSAFO for cheap RWA exit, LPs earning every side's fund yield plus fees, honest base yield about 3.6% plus fees; a permissionless variant (reUSD, USDC, PYUSD, EURC) first if restricted-asset controls block it. (3) Any-token and cross-chain entry — vault deposit and reUSD mint paid in USDC, EURC, XLM or another listed Stellar token: a one-transaction router swaps into RWA first (quote, route, fees, price impact and minimum-received floor shown; below the floor it aborts), then deposits or wraps. The same door opens cross-chain (roadmap, not tested yet): pay a supported asset on another chain (stablecoins first) and an aggregator/bridge route — Jumper / LI.FI, LayerZero-enabled routes, or another audited bridge where a Stellar route exists — delivers a Stellar asset for the local swap-and-deposit flow, with exit bridging back in reverse. Swap and bridge are only the entry route: vault collateral stays RWA, reUSD backing stays pure RWA with the $1 peg unchanged, and no position is credited until bridged funds finalize on Stellar and conversion fills at or above the floor. Needs deep RWA/reUSD pools, router aggregation, price-impact caps, all-or-nothing execution and issuer allowlist/KYC checks where RWA is restricted; cross-chain adds bridge contract/relayer/solver and wrapped-asset risk, source-chain finality and reorg risk, stuck transfers and quote expiry, so routes are allowlisted one by one with native assets preferred, per-chain/per-bridge/per-asset caps, finality confirmation before crediting, and a timeout/refund path — a failed bridge leg never touches existing collateral or backing. (4) Own borrow pool and LP — today the loan comes from Blend; RepayFi's own pool lets LPs supply USDC/EURC and earn borrow interest plus fees while vault positions draw liquid stablecoin against working RWA collateral, with a utilization rate curve, per-vault caps, reserve factor and bad-debt backstop, segregated from vault collateral so pool losses cannot drain the T-bill vaults; Blend stays as a parallel venue. (5) Trustless keeper — replace admin-driven self-repay with permissionless keeper execution paid a bounty from the yield it converts, snapshot or linear-vesting yield distribution closing the distribute_yield sandwich, and oracle-band checks that abort a tick on stale price. (6) Liquidation hardening — partial liquidation and auto-deleverage on stale oracle. (7) Mainnet multi-issuer backing, last — reUSD backing from mock mTBILL to live Stellar RWA, USDY first, then BENJI and eurSAFO, subject to issuer approval; the final step, not a near-term promise. None of this is live on mainnet; testnet mock RWA remains disclosed above.

## Submission-ready update (27 Dec 2026)

- Yield targets synced everywhere: Edge 9.73%, Moderate 7.79%, rwaEUR 6.26%,
  Basket 8.11%, Stable Delta 11.56%, Altcoin Maxi 8.50% target (7-11% variable).
  APR is variable, sourced per sleeve above, points TBA and excluded from APR.
- reUSD remains a pure 1:1 RWA wrapper ($1 peg, rebasing yield, redeem minus
  0.1%, no CDP/synthetic backing); xvRWA 2x/3x is optional and Edge-attached only.
- Evidence: 26/26 unit tests; external stress v28 115 steps; total stress
  240/240 across 10 wallets with 5 parallel. Full results, per-wallet tx
  hashes, and raw logs: [STRESS-TEST.md](STRESS-TEST.md). Auto-earn keeper footprint fix
  (`--no-cache` on sends plus one retry on footprint errors) verified on
  testnet ticks 23 and 25 Dec 2026; keeper/admin driven, not trustless.
- Disclosure stands: testnet mock RWA/sleeves, admin-backed yield, Blend reUSD
  borrow not live (on-ice, backstop unfunded), Aquarius registry-gated,
  Wallet connect (Freighter/Varial) verified in browser; full deposit flow still being verified end to end, residual risks above. Not mainnet-safe.
