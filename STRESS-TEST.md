# RepayFi Stress Test Results

On-chain stress testing on Stellar testnet, 19–20 Dec 2026. Fresh
friendbot-funded wallets (not the admin wallet), so what was proven is the
ordinary user flow. Every tx hash can be checked at
`https://stellar.expert/explorer/testnet/tx/<hash>`.

A stress test is not an audit: it proves the user flow runs on chain and
surfaces field issues; it does not prove the code has no bugs. Testnet mock
RWA, single-sig admin, keeper-backed self-repay — not mainnet proof, and not
claimed as such.

## Summary

| Round | Version | Date | Steps | Result |
|---|---|---|---|---|
| 1 | v7 | 19 Dec 2026 | all public features | passed, 4 field findings |
| 2 | v21 | 20 Dec 2026 | ~85 | passed, xvRWA joined |
| 3 | v26 | 20 Dec 2026 | 93 | passed, margin prices real |
| 4 | v28 | 20 Dec 2026 | 115 | passed, reUSD regression clean, 1 docs finding |
| 5 | v31 | 20 Dec 2026 | 240 (10 wallets, 5 parallel) | **240/240, 0 failed** |

Unit tests: **26/26 pass** (`cargo test`).

## Headline runs

- **v28 — 115 on-chain steps:** all public features pass (faucet, vault,
  reUSD mint/redeem, margin open 2x HF 1.80, claim, reborrow, withdraw,
  allocator, xvRWA 2x/3x deposit/redeem/stamp). Edge cases that must be
  rejected (amount 0, over-balance, expired deadline, failed min-out) were
  rejected correctly — a rejected edge case counts as a pass.
  Full report: [`stress-tests/stress-test-v28.md`](stress-tests/stress-test-v28.md),
  raw log: [`stress-tests/stress-v28-raw.log`](stress-tests/stress-v28-raw.log).
- **v31 — 240/240, 10 wallets, 5 parallel, 221.4s:** per wallet 24 steps —
  faucet mint, Edge/Moderate deposits, withdraw, reUSD mint/redeem, xv3
  funding+leveraged deposit/redeem, xv2 deposit/redeem, transfers to the next
  wallet, margin open 20 XLM 2x (HF exactly 1.80 on every wallet),
  set_self_repay, allocator set_mode. No tx failures, no sequence errors, no
  race reverts in vault NAV / xvRWA pool / pooled margin under concurrency.
  Full per-wallet report with tx hashes:
  [`stress-tests/stress-test-10wallet.md`](stress-tests/stress-test-10wallet.md).

## Full journal

[`STRESS_TEST_JOURNAL.md`](STRESS_TEST_JOURNAL.md) — all five rounds in
detail, the field findings each round produced, and what was honestly never
stress-tested (admin/oracle functions, `reset_epoch`, auto-trustline UI).
Tx tables for the early rounds are in [`TX_LEDGER.txt`](TX_LEDGER.txt).

## Known unresolved finding

Tight standalone-rebalance CLI budget (44-instruction difference), seen
identically in v21, v26, and v28. The function runs inside deposit/redeem,
so impact is limited to manual standalone calls. Disclosed, not hidden.
