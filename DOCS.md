# RepayFi Docs
## LP rewards
Swap fees from Aquarius USDC/EURC pools split by liquidity share. AQUA incentives per epoch, not fixed. ICE boost locking AQUA up to 250%. Risks impermanent loss, reward cuts, AQUA price.
## vRWA
Receipt that earns NAV rises with T-bill yield, vault receipt, SEP-41, redeem anytime burn at NAV. vRWA itself is not the liquid token; wrap it into wrRWA for external use. Points track deposits.
## wrRWA
Wrap vRWA 1:1 into the liquid token for LP/collateral, value accrues redemption rises, redeem instant to RWA minus 0.1% fee.
## How it works
Deposit mock T-bill, receive vRWA, borrow Blend loop PT Spectra Aquarius stable LP, self-repay yield to principal debt shrinks HF rises.
wrRWA system fixed locally (deployed testnet 19 Dec 2026): SEP-40 oracle client (Reflector lastprice/decimals, 14-decimal normalization, stale >1h blocks mint), admin NAV fallback bounded $0.50-$1.50 max 5% move stale >24h until issuer feed lists, mint/redeem/close/withdraw-excess priced at oracle NAV, position-owner instant redeem to RWA fee 0.1% to reserve (third-party redeem_burn capped to excess collateral, no double-claim), top_up, liquidation HF<1.25 with 5% bonus, pause blocks mint only exits open, burn does not erase debt.

Demo note: margin prices set XLM $0.12139, BlendUSDC $1, open 2x HF 1.80 field-tested. BlendUSDC trustline required before claim_proceeds/repay_blend (error 13 without). close_position fails after partial wrRWA transfer out. health_factor returns a huge sentinel with no position; UI shows -.

Architecture disclosure: pooled Blend commingled, Blend interest not reconciled, alt-account bypass possible. Vault yield sandwich, faucet Sybil, points balance-based. Admin single-sig, apply_pnl unbounded, first set_price free within absolute band. Persistent TTL incomplete, allocator advisory. Liquidation and admin/oracle not field-tested on a truly liquidatable position. Self-repay is keeper/admin driven, not trustless yet. RWA is mock mTBILL; production deJTRSY/YLDS path not proven. Tests: 19 total (allocator 3, margin 1, mock 1, vault 8, wrRWA 6); new guard functions verified on-chain, not all unit-tested.

## Update 20 Dec 2026 — liquid borrow, Stable Delta, Altcoin Maxi

Deposit collateral, borrow liquid to wallet, yield self-repays. Stable Delta: Gami 30%, sUSDe 25%, USDY 20%, PYUSD/USDC LP 20%, buffer 5%, blended 6.19% unlevered, about 11.56% at 2x internal leverage, max liquid borrow 50%. Altcoin Maxi CDXMHETRERYSAKDXP5A4MW3GJRTUFNQ7XETK32D7JJGQL6JZLSJVVPWD: XLM/USDC LP 35%, xSolvBTC/SolvBTC 25%, XLM/AQUA LP 15%, USDY 20%, buffer 5%, estimated 7-11% APR plus price gains, max liquid borrow 30% default 20%. Profit-taking rebalance optional per user; HF protection forced auto-ON below threshold. AQUA rewards auto-sell. Strategy locks at deposit. Sleeve routing mainnet is roadmap, testnet mock disclosed.

## xvRWA (20 Dec 2026)
2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Unliquidable leveraged token, funding position, redeem NAV, mock NAV oracle disclosed. Yield modes pay debt, compound, xvRWA, wrRWA.

## wrRWA pure wrapper update (20 Dec 2026)
wrRWA redesigned from CDP 150% to pure RWA T-bill wrapper 1:1: deposit RWA, mint wrRWA peg $1, yield distributed as rebasing balance growth (index rises, price stays $1), redeem instant to RWA minus 0.1% fee. No collateral ratio, no liquidation, no synthetic backing. New contract CATBS3QBILXXB3IA2CKV5GD6HZZJN3JKVISGV7GIDFV42CLEEYGNAZKK. Proven on-chain: mint 901, distribute_yield 34.3, balance 935.30, redeem 35.3 paid 35.2647. Soroswap testnet pair wrRWA/XLM CDUEXDMLK6IGAS5SR6IDAKZJ4LQEUAP43TPRJ65SQLXBIGATJWL42H4L seeded 100 wrRWA + 824 XLM, swap 8.24 XLM -> 0.987 wrRWA. Blend testnet pool CDCETYOH36A7N74HTVEIFNZQ3QHKTL5NQAFGLAGIFVH6JDPC3DZA56EW deployed with wrRWA/USDC reserves set; borrow not live yet (backstop + oracle price pending). Testnet backing mock mTBILL, yield keeper/admin driven, disclosed. Tests 25/25. Vaults, xvRWA, margin untouched.
