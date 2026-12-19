# RepayFi

Deposit RWA T-bill, get vRWA vault shares, yield pays borrow principal itself.
Lock RWA collateral 150%, mint wrRWA pegged $1, the liquid token for LP and external collateral.
Toggle self-repayment ON/OFF. Margin account health factor, PT Spectra loop, LP stable Aquarius.
Points are leaderboard tracking only, no token promise. Mock RWA on testnet, production path deJTRSY/YLDS wrapper.

Built for Stellar Hacks: Full Orbit (deadline 29 Dec 2026 20:00 UTC).
See `BLUEPRINT.txt` for product, numbers, risks and the 10-day plan,
and `SETUP.txt` for day-1 verification status.

## Status (19 Dec 2026)

Deployed on Stellar testnet (see contract IDs below) with a Freighter
frontend: connect wallet, mint mock mTBILL from the public faucet, deposit
into any of the 5 vaults.
24/24 unit tests pass (vault 8, margin 6, mock_rwa 1, wrapped_rwa 6, allocator 3) on soroban-sdk 30.
`stellar contract build` (CLI 30.0.1) succeeds for all 5 contracts. wrRWA is a separate collateral-backed stablecoin (lock RWA 150%, mint pegged $1, instant redeem to RWA minus 0.1% fee), not a wrap of vRWA.

### contracts/vault
Mock-RWA vault accounting: `deposit` mints shares at current NAV
(first deposit 1:1), `withdraw` burns shares at NAV, `nav` reports
NAV per share scaled by 10,000,000, `balance` / `points` /
`total_assets` / `total_shares` are views. Shares are a SEP-41 token
(`vRWA`, 7 decimals): `transfer`, `approve` / `allowance` with ledger
expiry, `transfer_from`, `burn` / `burn_from` (burn destroys shares
without redeeming assets, raising NAV for remaining holders; redeeming
is `withdraw`). vRWA is the vault receipt, not the liquid token; the liquid path is the
separate wrRWA stablecoin below. `accrue_yield` is admin-only and pulls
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

## Honest limitations

- Mock RWA on testnet: real Stellar RWA (YLDS, deJTRSY) is allowlisted,
  so the demo cannot hold the real asset. Production path is a wrapper
  over a freely transferable RWA token.
- Spectra PT (sw-deJTRSY, fixed 3.17%) and Aquarius stable LP rewards
  are mainnet venues; testnet equivalents are unverified, so the demo
  mocks PT/LP legs until a testnet venue is proven on-chain.
- Blend testnet pool was re-verified alive after the testnet reset and
  cross-contract borrow/repay/re-borrow are tested on-chain (see BLEND_TEST.txt).
  Sleeve execution is partial: `deploy_sleeve` supplies BlendUSDC to Blend
  (9,254,868 bTokens recorded); PT/LP/EURC sleeves remain allocator
  weights with mock/disclosed testnet legs, and keeper yield is admin-backed.
- Points are leaderboard tracking only. No token, no airdrop promise.
- APR figures in the blueprint are targets from live rates on
  19 Dec 2026, not guarantees; borrow rates can rise above yield.

## Testnet deployment (19 Dec 2026)
Throwaway Friendbot identity GD22NLRFQKQIAE2Q3QNH7C37AQVLBSPUV443QQEHCQAAUADDEYKMGHUV
- rwaUSD Edge vault CAJPOYZDHNRV4UAYNGFVEPLVXYDALGEADJHRWG26VPMGKXA23SWNX2RR
- rwaUSD Moderate vault CDPDIQ6TRTHSSTUQQMFFLBCPWM5QOUGBTXWGYUNIDCCAXAHVFYL2U24Y
- rwaEUR vault CDOK35UFWHKM5OW6QXCSMA7UZLVX2TPAT5KXGGQUJ2J4UYCUT2PSD73A
- Basket vault CDTF5IKF3Z6FW4YQX76RJYEZFDGKAJH6DUE5QZ6QDSXSQGBIJONZPB5R
- margin CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K
- mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4 (public faucet_mint, cap 10,000 mTBILL/call)
- wrapped_rwa (wrRWA collateral-backed stablecoin, separate from vault) CATBS3QBILXXB3IA2CKV5GD6HZZJN3JKVISGV7GIDFV42CLEEYGNAZKK
- allocator CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD
Verified live flow: faucet mint 1,000 mTBILL; deposit 10 mTBILL into each
of the 5 vaults -> 10 vRWA each, withdraw returns 10 mTBILL each; wrRWA
lock 150 mTBILL -> mint 100 wrRWA at HF 1.50, redeem returns 99.9 mTBILL,
withdraw_excess returns the 50 mTBILL buffer; margin Blend borrow,
repay-keep-collateral, re-borrow, per-asset factors and partial
liquidation tested on-chain; allocator Edge cap 4x.
Judges: Freighter on Testnet, fund via Friendbot, mint from faucet, deposit.
Stable Delta vault CCG5FKNIHOKGGPFXKCQIM3XTN25PXDMXDECQRQZULJBF6YPSE5UIHYWB target 9-12% cap 2x, sleeves core RWA Gami earnUSDC PYUSD/USDC LP Blend buffer, curator risk disclosed.
wrRWA redesigned collateral-backed stablecoin separate from vault: lock RWA 150%, mint peg $1, redeem instant to RWA minus 0.1% fee, HF guard 1.25, Reflector oracle. Mint positions are tracked per user: close_position burns the minted debt and returns the full locked collateral minus the 0.1% fee (lock 1,500, mint 1,000, close returns 1,499), and withdraw_excess releases collateral above the 150% requirement after a partial redeem, so the 50% buffer is never trapped. Contract code updated test pass, deployed testnet 19 Dec 2026.
wrRWA system fixed locally (deployed testnet 19 Dec 2026): SEP-40 oracle client (Reflector lastprice/decimals, 14-decimal normalization, stale >1h blocks mint), admin NAV fallback bounded $0.50-$1.50 max 5% move stale >24h until issuer feed lists, mint/redeem/close/withdraw-excess priced at oracle NAV, position-owner instant redeem to RWA fee 0.1% to reserve (third-party redeem_burn capped to excess collateral, no double-claim), top_up, liquidation HF<1.25 with 5% bonus, pause blocks mint only exits open, burn does not erase debt.
Re-audit 19 Dec 2026, all 5 contracts; fixes deployed to testnet and pushed to the private repo the same day.
CRITICAL fixed: vault accrue_yield was public unbacked NAV inflation -> admin-only and pulls real asset. Vault deposit without asset minted unbacked shares -> constructor sets admin+asset atomically, deposit always pulls SEP-41. Initialize front-running all contracts -> __constructor.
HIGH fixed: margin apply_pnl public mark manipulation -> admin/oracle only. repay_from_yield fake yield by user -> keeper/admin only. Leverage cap 8x vs web 4x -> 4x margin+allocator Edge/Degen. Points deposit-withdraw loop farming -> points = current share balance. First-deposit share inflation -> virtual offset 1000.
MEDIUM fixed: faucet repeat mint -> 10000 cap + 17280 ledger cooldown per address. Allocator APR inputs unbounded -> range check. Withdraw zero payout burning shares -> assert amount>0. Liquidate unauthenticated -> liquidator auth.
Residual disclosed: margin collateral on testnet is XLM because Blend testnet has no mTBILL reserve; allocator PT/LP/EURC sleeves are weights with mock/disclosed legs (Blend sleeve supply is live); mock RWA faucet testnet only; wrRWA NAV admin fallback until issuer SEP-40 feed lists; admin keys single-sig testnet; persistent storage TTL extension before mainnet; SEP-41 allowance/burn semantics standard.
Tests 24/24 pass.

## Known limitations (honest disclosure)
- Virtual offset leaves a small residual (about 50 stroops in the burn test) trapped in the vault; NAV, deposit and withdraw use the same offset formula.
- redeem_burn at par succeeds (payout 999 per 1000) and leaves orphan position debt; it reverts only when undercollateralized, when payout exceeds excess collateral above 150% backing.
- Persistent TTL is extended for vault balances on deposit and instance storage via extend_ttl; other persistent entries are not extended at all; extend_ttl only extends instance storage.
- Pooled Blend account, points are balance-based, allocator guards are advisory views.

Demo note: margin prices set XLM $0.12139, BlendUSDC $1, open 2x HF 1.80 field-tested. BlendUSDC trustline required before claim_proceeds/repay_blend (error 13 without). close_position fails after partial wrRWA transfer out. health_factor returns a huge sentinel with no position; UI shows -.

Architecture disclosure: pooled Blend commingled, Blend interest not reconciled, alt-account bypass possible. Vault yield sandwich, faucet Sybil, points balance-based. Admin single-sig, apply_pnl unbounded, first set_price free within absolute band. Persistent TTL incomplete, allocator advisory. Liquidation and admin/oracle not field-tested on a truly liquidatable position. Self-repay is keeper/admin driven, not trustless yet. RWA is mock mTBILL; production deJTRSY/YLDS path not proven. Tests: 19 total (allocator 3, margin 1, mock 1, vault 8, wrRWA 6); new guard functions verified on-chain, not all unit-tested.

## Update 20 Dec 2026 — liquid borrow, Stable Delta kept composition, Altcoin Maxi

- Concept: deposit RWA collateral, borrow stablecoin liquid to wallet, vault yield pays interest then principal. Leverage is internal vault engine, not a user slider. Strategy locks at deposit; users pick vault and toggles upfront, then withdraw, toggle profit-taking, or close. No manual sleeve intervention.
- Stable Delta kept composition: Gami earnUSDC 30% at 10.00%, Ethena sUSDe 25% at 5.02% (live on Stellar since 19 Nov 2026 via Stargate, delta-neutral funding plus staking, funding can go negative), Ondo USDY 20% at 3.81% (non-US only, small redeem slow), PYUSD/USDC Aquarius LP 20% at 6.04%, buffer 5%. Blended 6.19% unlevered, about 11.56% at 2x internal leverage borrow 0.82%. Max liquid borrow 50%.
- Altcoin Maxi vault testnet CDXMHETRERYSAKDXP5A4MW3GJRTUFNQ7XETK32D7JJGQL6JZLSJVVPWD (deploy tx 9f67866ea3c294e52e18d3fa4a7c5e0c25c47c7d44f40b13a19b10f8ff443524): XLM/USDC LP 35% at 7.54%, xSolvBTC/SolvBTC 25% at 5.68%, XLM/AQUA LP 15% small-pool cap, USDY anchor 20%, buffer 5%. Estimated 7-11% APR plus altcoin price gains. Max liquid borrow 30%, default 20%.
- No native LST or LRT on Stellar (not proof of stake). xSolvBTC, sUSDe, USDY already live on Stellar are used as-is; bridge operations are not RepayFi's, issuer and bridge risk disclosed.
- Auto-rebalance: profit-taking on altcoin rises is optional per user; off means gains ride untouched. HF below threshold forces auto-deleverage regardless of toggles. AQUA rewards auto-sell to XLM/USDC each epoch with slippage guard.
- Disclosure: sleeve routing to Gami, sUSDe, USDY, Aquarius LP and xSolvBTC is strategy design on testnet with mock RWA; live mainnet routing, allocator enforcement and keeper execution remain roadmap, not claimed live.

## xvRWA leveraged token (20 Dec 2026, testnet deployed)
Mooncake-style unliquidable leveraged token on vRWA: no lending, no liquidation, leveraged + funding positions, auto-rebalance, redeem at NAV. 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR, funding 0.82% annual, funding seeded 400 mTBILL per pool. Proven on-chain: deposit 100 into 3xvRWA, NAV +10%, price 1.30, redeem 130. Mock NAV oracle admin-set on testnet, disclosed. Yield modes: pay debt / compound / convert xvRWA / paid as wrRWA. Not risk free.

## Audit fix round (20 Dec 2026, external audit)
xvRWA: leveraged deposit capped by funding backing (leveraged <= funding/(leverage-1)), funding redeem locked to excess above backing, redeem min_out, admin NAV 24h cooldown + max 5% move (wrRWA pattern), funding fee single transfer (drag = credit exactly), LevPrice 1% floor + epoch reset, funding accrual does not advance ledger on zero drag. Margin: open_or_topup topup branch HF 1.25 guard on combined position. Redeployed: 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR, margin CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K. Verified on-chain: over-ratio leveraged deposit rejected. Tests 23/23.

## Audit fix round 2 (20 Dec 2026)
N-01 funding excess formula fixed: excess = max(0, fund_claim - backing), inception excess 0 verified on-chain. N-02 constructor stamps LastNavSet, first NAV set obeys 24h cooldown + 5% band, immediate pump rejected on-chain. Deposit at LevPrice floor closed. Residual disclosed: solvency is snapshot-only, NAV +5% makes claims exceed pool until funding tops up or leveraged redeems at cap with min_out protection; reset_epoch permissionless at floor, redeem before reset. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 24/24.

## Audit fix round 3 (20 Dec 2026)
Solvency cap in rebalance: lev_claim + fund_claim never exceeds pool, leveraged price scaled to what pool can pay. Reset epoch 24h grace after floor, holders redeem at floor first. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 25/25.

## Audit fix round 4 (20 Dec 2026)
Residual funding claim: fund_claim = pool - lev_claim, leveraged gains paid by funding side shrinking, total claims equal pool exactly. Upside payable again, unit test NAV +5% twice, 3x price about 1.30, redeem about 130 on 100. Demo seed overfunded funding 400 per pool. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 25/25.

## Audit fix round 5 (20 Dec 2026)
Funding redeem burns shares proportional to payout, backing keeps an owner. Deposit funding at fund_price 0 mints at par, top-up works when pool needs it most. Seed 400 synced. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 25/25.

## Audit fix round 6 (20 Dec 2026)
Fund price 0 resets old fund shares via fund epoch, top-up not diluted to wiped-out funders. Funding burn ceil division. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 25/25.

## Audit fix round 7 (20 Dec 2026)
Fund epoch reset 24h grace at zero price, old funders keep recovery option, no 1-stroop epoch grab. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 25/25.

## Audit fix round 8 (20 Dec 2026)
stamp_fund_zero() permissionless non-reverting starts fund-zero grace clock; call rebalance() or stamp_fund_zero() before deposit_funding at fund_price 0. Funding deposits freeze 24h during grace, disclosed. Redeployed 2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Tests 25/25.

## Field test (20 Dec 2026, external, ~85 on-chain steps)
All public features pass: faucet, vault, wrRWA mint to redeem_burn, margin open 2x HF 1.80 claim reborrow withdraw, allocator, xvRWA 2x/3x deposit redeem stamp. Edge cases rejected correctly. Margin prices set: XLM $0.12139, BlendUSDC $1. Notes: wrRWA close_position fails after partial transfer out (accounting correct, disclosed UI), repay_blend clear balance/trustline error, rebalance standalone CLI budget tight (use higher fee/instruction budget in CLI).

## UX fix (20 Dec 2026)
repay_blend clear error on insufficient BlendUSDC/trustline. UI auto-attempts BlendUSDC trustline on wallet connect. Margin redeployed CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K, prices set XLM $0.12139 BlendUSDC $1. Tests 25/25.

## wrRWA pure wrapper update (20 Dec 2026)
wrRWA redesigned from CDP 150% to pure RWA T-bill wrapper 1:1: deposit RWA, mint wrRWA peg $1, yield distributed as rebasing balance growth (index rises, price stays $1), redeem instant to RWA minus 0.1% fee. No collateral ratio, no liquidation, no synthetic backing. New contract CATBS3QBILXXB3IA2CKV5GD6HZZJN3JKVISGV7GIDFV42CLEEYGNAZKK. Proven on-chain: mint 901, distribute_yield 34.3, balance 935.30, redeem 35.3 paid 35.2647. Soroswap testnet pair wrRWA/XLM CDUEXDMLK6IGAS5SR6IDAKZJ4LQEUAP43TPRJ65SQLXBIGATJWL42H4L seeded 100 wrRWA + 824 XLM, swap 8.24 XLM -> 0.987 wrRWA. Blend testnet pool CDCETYOH36A7N74HTVEIFNZQ3QHKTL5NQAFGLAGIFVH6JDPC3DZA56EW deployed with wrRWA/USDC reserves set; borrow not live yet (backstop + oracle price pending). Testnet backing mock mTBILL, yield keeper/admin driven, disclosed. Tests 25/25. Vaults, xvRWA, margin untouched.
Oracle update: own SEP-40 mock oracle CC4NZBZTNRZFQCKOB5SSMSJJWIPEVLPNA6CBL4Q6RF2WIT24OS5YVPZG deployed, wrRWA pure and BlendUSDC priced $1.00 (10000000, 7 decimals), lastprice verified. Blend pool RepayFi wrRWA Pure CBEQCUSZ3RV6URDHH6VGTNUI7ONEBHBB4PMYCDUNLJ6H3RJZADJF6MN5 deployed with that oracle, reserves wrRWA index0 c_factor 85% and BlendUSDC index1 set, emissions config set, status 4 on-ice. Borrow not live: activation needs backstop threshold (about 50,000 BLND:USDC LP tokens per Blend docs), testnet backstop capital not funded. Shared Blend mock oracle untouched.
Other platforms: Soroswap wrRWA/USDC pair CDCQEYJPMALDI7QKSU4FNWFJCRYUC32BJ3ZLNBMGVZ5OMTOU35SVHBDZ seeded 0.8/0.8, swap 0.01 USDC -> 0.0098472 wrRWA. Aquarius testnet router CBCFTQSPDBAIZ6R6PJQKSQWKNKWH2QIV3I4J72SHWBIK3ADRRAM5A6GD init_standard_pool and init_stableswap_pool for wrRWA pairs revert Contract #13 (asset registry gate), pool not created there.
