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
into any of the 4 vaults.
18/18 unit tests pass (vault 8, margin 5, mock_rwa 1, wrapped_rwa 1, allocator 3) on soroban-sdk 30.
`stellar contract build` (CLI 30.0.1) succeeds: vault.wasm 14,336 bytes, margin.wasm 10,550 bytes, mock_rwa.wasm 8,429 bytes, wrapped_rwa.wasm 9,853 bytes (wrRWA 1:1 wrap of vRWA for LP/collateral use, wstETH-style).

### contracts/vault
Mock-RWA vault accounting: `deposit` mints shares at current NAV
(first deposit 1:1), `withdraw` burns shares at NAV, `nav` reports
NAV per share scaled by 10,000,000, `balance` / `points` /
`total_assets` / `total_shares` are views. Shares are a SEP-41 token
(`vRWA`, 7 decimals): `transfer`, `approve` / `allowance` with ledger
expiry, `transfer_from`, `burn` / `burn_from` (burn destroys shares
without redeeming assets, raising NAV for remaining holders; redeeming
is `withdraw`). vRWA is the vault receipt, not the liquid token: wrapping it 1:1 into
wrRWA gives the clean liquid SEP-41 for LP pools and external collateral. `accrue_yield` is a mock demo hook that raises
NAV; it must be removed or admin-gated before any mainnet use. Underlying asset leg is wired: `initialize(asset)` sets the SEP-41 RWA
asset once, `deposit` pulls asset user->vault and `withdraw` sends
asset vault->user via token client, proven by integration test against
contracts/mock_rwa (mTBILL SEP-41, admin mint, testnet demo only).

### contracts/margin
Health-factor margin position + self-repayment:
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
- rwaUSD Edge vault CAP3ZPTVPGMWL2VR5JCE6NGBOU7AI6XBPRXKMPD4EFM7HT6ZJUUB7WAQ
- rwaUSD Moderate vault CBEXGZLUY6GIPX6MOOUQBJNWNPX7FIGWSYI5OLRJIG5XBXNYUS443CCF
- rwaEUR vault CCCZCSY76T77OTAIFWCNNKMIJHE4PP3MUWELSJKYDRF6V6ZH3JR43EFK
- Basket vault CCTMJFB7AXPDHUVB3QOL76KUIMMDBCPURXFI6EK5XZ4KA4CF7SXVQGNW
- margin CC2BSUFHKHZO7FHRRD6F5PAZDVKIWNIZVBGD26EFYRYTYTZ6HUNXRA72
- mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4 (public faucet_mint, cap 10,000 mTBILL/call)
- wrapped_rwa (wrRWA, wraps Edge vRWA) CCNNKI4LUTKIR3IRWDST6UHSX25I4O5PEIGXLNF76O5C3ASLTQ6U6YDW
- allocator CAXRBSGCONWXP6TGRAQRMF3VRR324CWRCOH3YRODV2XLOTR5MCP6BS6F
Verified live flow: faucet mint 1,000 mTBILL, deposit 100 -> 100 vRWA, wrap 50 -> 50 wrRWA,
margin 3x debt 200, health factor 1.35, self-repay ON, allocator Edge weights read back.
Judges: Freighter on Testnet, fund via Friendbot, mint from faucet, deposit.
Stable Delta vault CADNRMH4DQFJXQ4SHW2Z7FZSPIB7VSFYGDGSRBO6NGXSCAY7WI4DCSCH target 9-12% cap 2x, sleeves core RWA Gami earnUSDC PYUSD/USDC LP Blend buffer, curator risk disclosed.
wrRWA redesigned collateral-backed stablecoin separate from vault: lock RWA 150%, mint peg $1, redeem instant to RWA minus 0.1% fee, HF guard 1.25, Reflector oracle. Mint positions are tracked per user: close_position burns the minted debt and returns the full locked collateral minus the 0.1% fee (lock 1,500, mint 1,000, close returns 1,499), and withdraw_excess releases collateral above the 150% requirement after a partial redeem, so the 50% buffer is never trapped. Contract code updated test pass, NOT deployed yet, old testnet wrRWA address superseded pending deploy approval.
wrRWA system fixed locally (not deployed, not pushed): SEP-40 oracle client (Reflector lastprice/decimals, 14-decimal normalization, stale >1h blocks mint), admin NAV fallback bounded $0.50-$1.50 max 5% move stale >24h until issuer feed lists, mint/redeem/close/withdraw-excess priced at oracle NAV, position-owner instant redeem to RWA fee 0.1% to reserve (third-party redeem blocked, no double-claim), top_up, liquidation HF<1.25 with 5% bonus, pause blocks mint only exits open, burn does not erase debt.
Re-audit 19 Dec 2026, all 5 contracts, local only not deployed not pushed.
CRITICAL fixed: vault accrue_yield was public unbacked NAV inflation -> admin-only and pulls real asset. Vault deposit without asset minted unbacked shares -> constructor sets admin+asset atomically, deposit always pulls SEP-41. Initialize front-running all contracts -> __constructor.
HIGH fixed: margin apply_pnl public mark manipulation -> admin/oracle only. repay_from_yield fake yield by user -> keeper/admin only. Leverage cap 8x vs web 4x -> 4x margin+allocator Edge/Degen. Points deposit-withdraw loop farming -> points = current share balance. First-deposit share inflation -> virtual offset 1000.
MEDIUM fixed: faucet repeat mint -> 10000 cap + 17280 ledger cooldown per address. Allocator APR inputs unbounded -> range check. Withdraw zero payout burning shares -> assert amount>0. Liquidate unauthenticated -> liquidator auth.
Residual disclosed: margin is position-math accounting, no collateral custody or Blend borrow yet; allocator is weights/guard view, does not move funds; mock RWA faucet testnet only; wrRWA NAV admin fallback until issuer SEP-40 feed lists; admin keys single-sig testnet; persistent storage TTL extension before mainnet; SEP-41 allowance/burn semantics standard.
Tests 23/23 pass.
