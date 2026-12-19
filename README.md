# RepayFi

Deposit RWA T-bill, get liquid share token, yield pays borrow principal itself.
Toggle self-repayment ON/OFF. Margin account health factor, PT Spectra loop, LP stable Aquarius.
Points are leaderboard tracking only, no token promise. Mock RWA on testnet, production path deJTRSY/YLDS wrapper.

Built for Stellar Hacks: Full Orbit (deadline 29 Dec 2026 20:00 UTC).
See `BLUEPRINT.txt` for product, numbers, risks and the 10-day plan,
and `SETUP.txt` for day-1 verification status.

## Status (19 Dec 2026)

Accounting layer plus SEP-41 share token implemented and unit-tested
locally; not yet deployed.
15/15 unit tests pass (vault 8, margin 5, mock_rwa 1, wrapped_rwa 1) on soroban-sdk 30 — SDK 23
testutils no longer compiles against current transitive deps.
`stellar contract build` (CLI 30.0.1) succeeds: vault.wasm 14,336 bytes, margin.wasm 10,550 bytes, mock_rwa.wasm 8,429 bytes, wrapped_rwa.wasm 9,853 bytes (wrRWA 1:1 wrap of rRWA for LP/collateral use, wstETH-style).
Deploying to testnet needs a testnet identity (Friendbot-funded) — that
step waits for the owner's explicit go, no wallet has been created.

### contracts/vault
Mock-RWA vault accounting: `deposit` mints shares at current NAV
(first deposit 1:1), `withdraw` burns shares at NAV, `nav` reports
NAV per share scaled by 10,000,000, `balance` / `points` /
`total_assets` / `total_shares` are views. Shares are a SEP-41 token
(`rRWA`, 7 decimals): `transfer`, `approve` / `allowance` with ledger
expiry, `transfer_from`, `burn` / `burn_from` (burn destroys shares
without redeeming assets, raising NAV for remaining holders; redeeming
is `withdraw`). That makes shares liquid and pullable by the margin
contract as collateral. `accrue_yield` is a mock demo hook that raises
NAV; it must be removed or admin-gated before any mainnet use. Underlying asset leg is wired: `initialize(asset)` sets the SEP-41 RWA
asset once, `deposit` pulls asset user->vault and `withdraw` sends
asset vault->user via token client, proven by integration test against
contracts/mock_rwa (mTBILL SEP-41, admin mint, testnet demo only).

### contracts/margin
Arcadia-style margin position + Altitude-style self-repayment:
`open(collateral, leverage_bps)` (1x-8x) takes on
debt = collateral x (leverage - 1); `health_factor` is
position value x 90% liquidation factor / debt, scaled by 10,000,000,
liquidation line at 1.0; `set_self_repay` toggles whether
`repay_from_yield` routes yield into debt repayment (OFF = yield
accumulates, borrow fee runs); `liquidate` only fires below HF 1.0;
`unwind` repays debt and returns equity. `apply_pnl` is a mock oracle
hook for the demo; Blend borrow and Reflector/RedStone pricing land
in the D4-7 step.

## Honest limitations

- Mock RWA on testnet: real Stellar RWA (YLDS, deJTRSY) is allowlisted,
  so the demo cannot hold the real asset. Production path is a wrapper
  over a freely transferable RWA token.
- Spectra PT (sw-deJTRSY, fixed 3.17%) and Aquarius stable LP rewards
  are mainnet venues; testnet equivalents are unverified, so the demo
  mocks PT/LP legs until a testnet venue is proven on-chain.
- Blend testnet pool address in the blueprint predates the 16 Dec 2026
  testnet reset and must be re-verified on-chain before use.
- Points are leaderboard tracking only. No token, no airdrop promise.
- APR figures in the blueprint are targets from live rates on
  19 Dec 2026, not guarantees; borrow rates can rise above yield.

## Testnet deployment (19 Dec 2026)
Throwaway Friendbot identity GD22NLRFQKQIAE2Q3QNH7C37AQVLBSPUV443QQEHCQAAUADDEYKMGHUV
- vault CD6EMY7JSOVMBLOLKIFDADJ5SRKV6HKZQNAH5MJLLLJNWHCVJFDGFJH7
- margin CC2BSUFHKHZO7FHRRD6F5PAZDVKIWNIZVBGD26EFYRYTYTZ6HUNXRA72
- mock_rwa CA63ONRMRRXSTJTNGCYPSENG2U4QWJULTP7ICEQJMY3ZC6ZMYIZQQYEY
- wrapped_rwa CAY3UZF4QF4UJSEHFAIJWSNO7ATXQDXDRETBVQOP3YUKLTLGOB2RKWJT
- allocator CAXRBSGCONWXP6TGRAQRMF3VRR324CWRCOH3YRODV2XLOTR5MCP6BS6F
Verified live flow: mint 1,000 mTBILL, deposit 100 -> 100 rRWA, wrap 50 -> 50 wrRWA,
margin 3x debt 200, health factor 1.35, self-repay ON, allocator Edge weights read back.
Faucet update: mock_rwa CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4 public faucet_mint cap 10,000 mTBILL/call, vault CDVO6YJIXXQCN7OQMGSGIFRLC3YAN3FUVK7F2KLQFZE6IAUX77K5FRCW, wrapped CCFLKDRZUSBL6IGPME34WOF4A7RDILCHNKAASYTUK6252TI52DQWHD3W. Judges mint then deposit via Freighter testnet.
Vault addresses testnet: Edge CDVO6YJIXXQCN7OQMGSGIFRLC3YAN3FUVK7F2KLQFZE6IAUX77K5FRCW, Moderate CBDVYL5M42JUCR2WPTZE4KUH5QKNCPRRMGDA5A5NI7Z6CKEUBHREVATX, rwaEUR CD674WUYW3VSPBNFUDYCSKLI66N2L3WIWQK2ELAVFVCGDEVWP5MUXTSD, Basket CDUAWFL242RVZROWUV277GBVCY5Z5FZNJY3XS4VVYGLM4UEXIYUFM67A.
