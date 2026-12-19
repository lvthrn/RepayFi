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

Demo note: XLM margin 2-4x rejected by Blend nominal accounting, practical about 1.01x on 100 XLM. BlendUSDC trustline required before claim_proceeds/repay_blend (error 13 without). close_position fails after partial wrRWA transfer out. health_factor returns a huge sentinel with no position; UI shows -.

Architecture disclosure: pooled Blend commingled, Blend interest not reconciled, alt-account bypass possible. Vault yield sandwich, faucet Sybil, points balance-based. Admin single-sig, apply_pnl unbounded, first set_price free within absolute band. Persistent TTL incomplete, allocator advisory. Liquidation and admin/oracle not field-tested on a truly liquidatable position. Self-repay is keeper/admin driven, not trustless yet. RWA is mock mTBILL; production deJTRSY/YLDS path not proven. Tests: 19 total (allocator 3, margin 1, mock 1, vault 8, wrRWA 6); new guard functions verified on-chain, not all unit-tested.
