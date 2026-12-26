# Security and disclosure

> Honest limits, tests and stress.

## Disclosure

- Mock RWA, admin keeper, admin single-sig
- Pooled Blend commingling, allocator advisory, TTL incomplete
- Liquidation/oracle not field-tested on a truly liquidatable position
- Blend pool on-ice, backstop not funded; Aquarius registry gate

## Proof

- Tests 26/26
- Stress 240/240, 10 wallets, 5 parallel; full results and errors in [STRESS-TEST.md](../../STRESS-TEST.md)
- reUSD mint/yield/redeem proven on-chain; tx hashes in ../evidence/TX_LEDGER.txt
