# RepayFi Docs
## LP rewards
Swap fees from Aquarius USDC/EURC pools split by liquidity share. AQUA incentives per epoch, not fixed. ICE boost locking AQUA up to 250%. Risks impermanent loss, reward cuts, AQUA price.
## vRWA
Receipt that earns NAV rises with T-bill yield, vault receipt, SEP-41, redeem anytime burn at NAV. vRWA itself is not the liquid token; wrap it into wrRWA for external use. Points track deposits.
## wrRWA
Wrap vRWA 1:1 into the liquid token for LP/collateral, value accrues redemption rises, redeem instant to RWA minus 0.1% fee.
## How it works
Deposit mock T-bill, receive vRWA, borrow Blend loop PT Spectra Aquarius stable LP, self-repay yield to principal debt shrinks HF rises.
