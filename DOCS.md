# RepayFi Docs
## LP rewards
Swap fees from Aquarius USDC/EURC pools split by liquidity share. AQUA incentives per epoch, not fixed. ICE boost locking AQUA up to 250%. Risks impermanent loss, reward cuts, AQUA price.
## vRWA
Receipt that earns NAV rises with T-bill yield, vault receipt, SEP-41, redeem anytime burn at NAV. vRWA itself is not the liquid token; reUSD is the separate liquid path, minted 1:1 from RWA directly, not a wrap of vRWA. Points track deposits.
## reUSD
Deposit RWA 1:1, mint reUSD peg $1 for LP/collateral, balance rebases up with T-bill yield, redeem instant to RWA minus 0.1% fee. No collateral ratio, no liquidation.
## How it works
Deposit mock T-bill, receive vRWA, borrow Blend loop PT Spectra Aquarius stable LP, self-repay yield to principal debt shrinks HF rises.

Payoff simulator: Deposit page sliders for deposit amount and borrow percent (Altcoin Maxi cap 30% default 20%, others cap 50%), vault APR minus 0.82% Blend USDC borrow rate, monthly yield, borrow interest, net repay, estimated payoff month and debt bars. Self-repay OFF shows debt staying with interest accruing. Estimate only, APR variable. Example Edge deposit 1000 borrow 50%: yield $8.11/month, interest $0.34/month, net repay $7.77/month at first, estimated payoff month 64.
Demo note: margin prices set XLM $0.12139, BlendUSDC $1, open 2x HF 1.80 field-tested. BlendUSDC trustline required before claim_proceeds/repay_blend (error 13 without).

Architecture disclosure: pooled Blend commingled, Blend interest not reconciled, alt-account bypass possible. Vault yield sandwich, faucet Sybil, points balance-based. Admin single-sig, apply_pnl unbounded, first set_price free within absolute band. Persistent TTL incomplete, allocator advisory. Liquidation and admin/oracle not field-tested on a truly liquidatable position. Self-repay is keeper/admin driven, not trustless yet. RWA is mock mTBILL; production deJTRSY/YLDS path not proven. Tests: 26 total (allocator 3, leveraged_token 6, margin 1, mock 1, vault 8, reUSD 7); new guard functions verified on-chain, not all unit-tested.

## Update 20 Dec 2026 — liquid borrow, Stable Delta, Altcoin Maxi

Deposit collateral, borrow liquid to wallet, yield self-repays. Stable Delta: Gami 30%, sUSDe 25%, USDY 20%, PYUSD/USDC LP 20%, buffer 5%, blended 6.19% unlevered, about 11.56% at 2x internal leverage, max liquid borrow 50%. Altcoin Maxi CDXMHETRERYSAKDXP5A4MW3GJRTUFNQ7XETK32D7JJGQL6JZLSJVVPWD: XLM/USDC LP 35%, xSolvBTC/SolvBTC 25%, XLM/AQUA LP 15%, USDY 20%, buffer 5%, UI target 8.50% APR, estimated range 7-11% variable plus price gains, max liquid borrow 30% default 20%. Profit-taking rebalance optional per user; HF protection forced auto-ON below threshold. AQUA rewards auto-sell. Strategy locks at deposit. Sleeve routing mainnet is roadmap, testnet mock disclosed.

## xvRWA (20 Dec 2026)
2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK, 3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR. Unliquidable leveraged token, funding position, redeem NAV, mock NAV oracle disclosed. Yield modes pay debt, compound, xvRWA, reUSD.

## reUSD pure wrapper update (20 Dec 2026)
reUSD redesigned from CDP 150% to pure RWA T-bill wrapper 1:1: deposit RWA, mint reUSD peg $1, yield distributed as rebasing balance growth (index rises, price stays $1), redeem instant to RWA minus 0.1% fee. No collateral ratio, no liquidation, no synthetic backing. New contract CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V. Historical proof on superseded pre-rename contract: mint 901, distribute_yield 34.3, balance 935.30, redeem 35.3 paid 35.2647. Current reUSD proof: mint 100, distribute_yield 10, balance 110, redeem 11 paid 10.989. Current Soroswap pools reUSD/XLM CD32HYJEJ3EJLSU4S4K6LIPIJ5E5TQ4POHUSKI4Q3POPOKJXCDNEGXSO and reUSD/USDC CCU5GN7S2L3IPOGQSW73BWS4423T5QGXXPUJYJITPIHLNUIW4ZACPZS6, swaps proven. Superseded pools CDUEXDMLK6IGAS5SR6IDAKZJ4LQEUAP43TPRJ65SQLXBIGATJWL42H4L and CDCETYOH36A7N74HTVEIFNZQ3QHKTL5NQAFGLAGIFVH6JDPC3DZA56EW are historical only. Testnet backing mock mTBILL, yield keeper/admin driven, disclosed. Tests 26/26. Vaults, xvRWA, margin untouched.

reUSD audit fix 20 Dec 2026: mint rounding changed from ceil to floor shares (ceil printed money at index >= 2: 1 stroop minted 1 share worth 2 balance), dust mint reverts, regression test at index 2.0, tests 26/26. Redeployed reUSD CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V, mint/yield/redeem proven on-chain, tx hashes in TX_LEDGER.txt. Disclosure: distribute_yield sandwich risk — mint before a keeper distribution and redeem after captures yield not earned over the holding period and dilutes existing holders; keeper/admin timing risk on testnet, not yet mitigated in contract. Roadmap mitigation: small scheduled distributions, holder snapshot before distribution, or linear index vesting per ledger. Not trustless.


Blend pool reUSD current CCDTLWTNBK7R4JJIWHYAMNKNOD3MV2QTWIVRNOVMOWHNXH7ISTGEUAZX deployed 20 Dec 2026 via factory, own oracle, reserves reUSD index0 c_factor 85% l_factor 90% and BlendUSDC index1 c/l 95%, emissions 50/50 set, status 6 on-ice: supply and borrow simulation rejected Contract #1206, update_status #1204, activation needs backstop threshold about 50,000 BLND:USDC LP tokens, testnet backstop not funded, borrow not live.
