# RepayFi Stress Test Results

On-chain stress testing on Stellar testnet, 19–20 Dec 2026. Fresh
friendbot-funded wallets (not the admin wallet), so what was proven is the
ordinary user flow. Every tx hash can be checked at
`https://stellar.expert/explorer/testnet/tx/<hash>`.

A stress test is not an audit: it proves the user flow runs on chain and
surfaces field issues; it does not prove the code has no bugs. Testnet mock
RWA, single-sig admin, keeper-backed self-repay. This is not mainnet proof.

## Summary

| Round | Version | Date | Steps | Result |
|---|---|---|---|---|
| 1 | v7 | 19 Dec 2026 | all public features | passed, 4 field findings |
| 2 | v21 | 20 Dec 2026 | ~85 | passed, xvRWA joined |
| 3 | v26 | 20 Dec 2026 | 93 | passed, margin prices real |
| 4 | v28 | 20 Dec 2026 | 115 | passed, reUSD regression clean, 1 docs finding |
| 5 | v31 | 20 Dec 2026 | 240 (10 wallets, 5 parallel) | 240/240, 0 failed |

Unit tests: 26/26 pass (`cargo test`).

## Headline runs

- v28, 115 on-chain steps: all public features pass (faucet, vault,
  reUSD mint/redeem, margin open 2x HF 1.80, claim, reborrow, withdraw,
  allocator, xvRWA 2x/3x deposit/redeem/stamp). Edge cases that must be
  rejected (amount 0, over-balance, expired deadline, failed min-out) were
  rejected correctly. A rejected edge case counts as a pass.
  Full report: [`stress-tests/stress-test-v28.md`](stress-tests/stress-test-v28.md),
  raw log: [`stress-tests/stress-v28-raw.log`](stress-tests/stress-v28-raw.log).
- v31, 240/240, 10 wallets, 5 parallel, 221.4s: per wallet 24 steps:
  faucet mint, Edge/Moderate deposits, withdraw, reUSD mint/redeem, xv3
  funding+leveraged deposit/redeem, xv2 deposit/redeem, transfers to the next
  wallet, margin open 20 XLM 2x (HF exactly 1.80 on every wallet),
  set_self_repay, allocator set_mode. No tx failures, no sequence errors, no
  race reverts in vault NAV / xvRWA pool / pooled margin under concurrency.
  Full per-wallet report with tx hashes:
  [`stress-tests/stress-test-10wallet.md`](stress-tests/stress-test-10wallet.md).

## Full journal

[`STRESS_TEST_JOURNAL.md`](docs/evidence/STRESS_TEST_JOURNAL.md) covers all five rounds in
detail, the field findings each round produced, and what was honestly never
stress-tested (admin/oracle functions, `reset_epoch`, auto-trustline UI).
Tx tables for the early rounds are in [`TX_LEDGER.txt`](docs/evidence/TX_LEDGER.txt).

## Known unresolved finding

Tight standalone-rebalance CLI budget (44-instruction difference), seen
identically in v21, v26, and v28. The function runs inside deposit/redeem,
so impact is limited to manual standalone calls. Disclosed, not hidden.

## Errors and failures, honestly

- v28: every FAIL was an edge case that should be rejected, except two.
  Standalone xv3 `rebalance` failed with budget `exceeded_limit` (same in
  v21 and v26; it works inside deposit/redeem). Non-admin `set_paused` and
  `distribute_yield` stopped at the CLI for missing admin signing key, so
  admin auth is enforced at signing, but that is not proof of a contract
  revert. Those admin paths were not tested.
- v28 also caught a docs bug, not a contract bug: README/TX_LEDGER pointed
  at an old margin deployment without the top-up HF guard. A simulated
  4x top-up passed there and was rejected on the current margin contract.
  Pointers were synced to the current contract after that round.
- 10-wallet run, first attempt: `stellar keys generate --fund` could not
  reach friendbot through the CLI, so the first step failed across wallets.
  That was tooling, not contracts. Wallets were funded over friendbot HTTP
  and the full flow reran clean at 240/240.
- One timing observation in the clean run: wallet-6 read a reUSD balance of
  101.0 instead of 99.9999999 because wallet-5's 1 reUSD transfer landed
  before wallet-6's balance check. Correct behavior, recorded anyway.
- Never stress-tested in any round: admin/oracle functions, `reset_epoch`,
  and the auto-trustline UI in a real browser wallet.

## Transaction list

Per-wallet tx hashes for all 240 steps are in
[`stress-tests/stress-test-10wallet.md`](stress-tests/stress-test-10wallet.md).
The v28 report and raw log are in
[`stress-tests/stress-test-v28.md`](stress-tests/stress-test-v28.md) and
[`stress-tests/stress-v28-raw.log`](stress-tests/stress-v28-raw.log).
Earlier rounds are tabulated in [`TX_LEDGER.txt`](docs/evidence/TX_LEDGER.txt).
