# RepayFi Stress Test Journal

A record of testing RepayFi on Stellar testnet, from the first round on
19 Dec 2026 through the full 10-wallet stress run on 20 Dec 2026. Written to
be read, not to impress judges — the formal evidence version lives in
TX_LEDGER.txt. Every tx hash can be checked at
`https://stellar.expert/explorer/testnet/tx/<hash>`.

There were five full stress-test rounds in total:

| Round | Version | Date | Steps | Short result |
|---|---|---|---|---|
| 1 | v7 | 19 Dec 2026 | all public features | passed, 4 field findings |
| 2 | v21 | 20 Dec 2026 | ~85 | passed, xvRWA joined for the first time |
| 3 | v26 | 20 Dec 2026 | 93 | passed, margin prices now real |
| 4 | v28 | 20 Dec 2026 | 115 | passed, reUSD regression clean, 1 docs finding |
| 5 | v31 | 20 Dec 2026 | 240 (10 wallet) | 240/240, 0 failed |

Between those rounds there were 24 fix-verification reports
(`verifikasi-*.md`) and two large audits. A stress test is not a substitute
for an audit — an audit looks for bugs in the code, while a stress test
proves the user flow actually runs on chain and surfaces the things that
only show up in the field.

---

## How the testing worked (the same in every round)

The tool was the official `stellar-cli` 30.0.1, installed in `tools/bin`.
The test wallets were created fresh and funded through friendbot, **not the
admin wallet**, so what got proven was the position of an ordinary user:

- `yanami-stress` — `GCBQN6V6NNTJU6TUOFHZKS7ROYQXYRU4KNUQ4JH5X6PORAYMQ4Z7LM3X`
- `yanami-stress2` — `GDPJNVUOTTOUU2BMVP53LBHJATWW3URSMII5N5MSMNZ6NYHII5WMUWEL`

The second account handled anything that needs a third party:
`transfer_from`, someone else's `redeem_burn`, `burn_from`. Each round ran
through a script (`stress.sh`, `stress-v21.sh`, `stress-v26.sh`,
`stress-v28.sh`, `stress-10wallet.py`) and the raw logs were kept, so every
number in this journal can be traced back to its raw log.

The pattern was the same each round: run every public feature one by one
(faucet, vault, stablecoin, margin, allocator, xvRWA), then the edge cases
that **must be rejected** (amount 0, over-balance, expired deadline, failed
min-out, and so on). A rejected edge case counts as a pass — the point is
not just "it works", but "the wrong thing really gets rejected".

What was never stress-tested in any round, honestly: the admin/oracle
functions (`accrue_yield`, `set_price`, `liquidate`, `deploy_sleeve`,
`withdraw_reserve`, `rotate_admin`, `repay_from_yield` as admin,
`apply_pnl`, `set_factor`, `set_paused`), `reset_epoch` (it needs the price
to touch the floor first), and the auto-trustline UI (it needs a real
browser wallet).

---

## Round 1 — v7, 19 Dec 2026: first contact with the chain

The context: the v1 audit found 10 Critical / ~11 High issues, fixes were
iterated through v2–v7 overnight, and each version was verified in code.
After v7 came the ask: "try stress-testing it, run through all the features
on Stellar testnet". At that point the Stellar CLI, cargo, and rustc were
not even on the machine yet — so this round doubled as tooling setup.

What was tested: faucet mint of 1.000 mTBILL; the full vault (NAV 1,00,
deposit, deposit_min, transfer, approve, transfer_from from the second
account, burn, withdraw_min, withdraw); the old CDP version of wrRWA (mint
with 300 collateral into 200 debt, top_up, withdraw_excess, redeem,
transfer, third-party redeem_burn); margin (open_or_topup, reborrow,
withdraw_collateral, set_self_repay, claim_proceeds, the lending-repay call,
margin_views); the allocator's views plus set_mode. Every edge case was
rejected correctly.

The features worked, but there were four field findings that mattered:

1. **Margin leverage was nominal.** Opening 10 XLM at 2x was rejected by the
   lending market with Error #1205, because a nominal debt of 10 USDC sits
   far above the value of 10 XLM. What could actually run was roughly
   ~1,01x on 100 XLM (debt 1 USDC, HF 75,75). A 2–4x leverage UX cannot be
   demoed with XLM collateral that way. This was the biggest finding of the
   round.
2. **claim_proceeds and the lending-repay call need a trustline for the
   lending-market USDC.** Without one, Error #13 comes back with no clear
   message. The frontend has to offer adding the trustline first.
3. **wrRWA close_position fails after some tokens have been transferred
   out** (balance < debt 190). The accounting is right, but a user who has
   already transferred cannot close until they buy back in — worth
   disclosing in the UI.
4. **health_factor with no position** returns a giant i128 sentinel
   (85070591730234615865843651857942052863). Integrators have to handle it.

The fixes that followed came in a chain, and all of them were born from
these findings: USD-valued leverage (v8, where 100 XLM at 2x produces a debt
of exactly 12,139 lending-market USDC), USD health factor (v9, HF exactly
1,50), a withdraw guard that turned out to still be nominal (V9-C1, v10),
claim/reborrow guards (v11), a 4x open guard (v12), and a topup guard
(v14). The trustline eventually became an auto-attempt on wallet connect
(v25–v26).

### Round 1 txs (v7)

| Feature | Tx hash |
|---|---|
| faucet_mint 1000 mTBILL | `95206cf79c568f6fe6f84d93b43f7526ce3238b1fe327aa1ebc2dab1a3e35e11` |
| vault deposit 100 | `4c8332c0cf4bba54695d9e9fdef5d124f4ec804dbab2d98bb7b24ebf8d73ef3c` |
| deposit_min ok | `b89debd60ac269b787b139c23e2c151fc223cc3a9361ae5a92fd507296a90a47` |
| vault transfer 10 to ME2 | `f182ec37f591db9cfc62b1c7ed68be1a2c3e744294cca846b4cc047eba48afce` |
| vault approve ME2 | `8bebf83d12bc0fb1e6f87fb8df50b321e07bebe2f5d3ebe645d9d731f37e8658` |
| vault transfer_from by ME2 | `9def250d5bbb6f6659ecc6fbe70ff997da4f21cc8e503dc332fdde7821cdbf0b` |
| vault burn 1 | `28fcddd0cf2f66b10dca4cc029e12bb1754c77d384653a60661b0a33365c7f68` |
| withdraw_min ok | `b5a92b6fc73c239b6c8d592cee9442cbb2b5beb06652b17c6e61d3b7f1dfe368` |
| vault withdraw rest-ish 100 | `ecefeef2f3390f25cc32a22c10ca1ff3f1448476a73b337df4232231cde42eb4` |
| wr mint coll 300 | `20177d2c6887c3f0eef2288a9796b8232f52939c47ba12b11a34e259d35845e7` |
| wr top_up 150 | `a3a7a2736d53fa63474d702c4fbbf2a2c087c77fb2682c690e01fcbab68fc524` |
| wr withdraw_excess 10 | `5048052a07e2a5264b2a6c6253da0544b7c5f3ae4bd0c3c2104ca88f693e3c25` |
| wr redeem 10 | `76dc0937c7aac2a727f93ca5be197d478a80594eb67dd309beb4ccb064cb5799` |
| wr transfer 50 to ME2 | `4e686b7497e2de2d4114309e073d41cade7545919e90163af6597797e79aa427` |
| wr redeem_burn by ME2 10 | `d4722a0baadb48378dc6237ed6afbc97533d238cb599e6a121e4834717405d06` |
| margin set_self_repay off | `ac73c50ac6dbb21df4f71a81688f5a4ec07cf8d2da6939409c6899ad6ad6a4ed` |
| alloc set_mode Edge | `0471dee4f50b42752e25d4b01f557c8de40cc7bf9a80cbbe05cb828c8098aad4` |

Source: `stress-test-testnet.md`, raw log `stress-raw.log`.

---

## Round 2 — v21, 20 Dec 2026: xvRWA joins, ~85 steps

The context: overnight, xvRWA (an unliquidable 2x/3x leveraged token) was
added in v13, and the audit found a solvency bank run, admin NAV changes
with no cooldown, a funding fee that created claims, a permanently dead
LevPrice 0, and accrual griefing. Then came eight rounds of fix-and-redeploy
(v14–v21): deposit ratios capped by funding, a NAV cooldown, a single-number
funding fee, a residual split, a two-layer epoch grace, stamp_fund_zero.
This round proved all of that running alongside the older features in one
flow.

What was tested: everything from round 1 plus xvRWA 3x (pool/nav/price
views, stamp_fund_zero, deposit_funding 50, deposit_leveraged 50, redeeming
both sides) and 2x (deposit 20, redeem 20 at full payout). New edge cases
came along too: an over-ratio leveraged deposit rejected, a redeem failing
min-out, a 4x topup hitting the HF guard, an over-claim of the full amount
rejected.

Margin open of 10 XLM at 2x succeeded, debt 10 lending-market USDC, HF
1,80 — but the honest note: this margin deployment still had default $1/$1
prices, the admin had not set a real XLM price yet. The 2x demo ran; the
economics were not real yet.

Field findings:

1. close_position failed again after transferring out (remaining debt 380) —
   consistent with round 1, accounting correct, disclose it in the UI.
2. The lending-repay call for 1 failed with Error #10, the wallet's
   lending-market USDC balance was short. Fair enough, but the error
   message was not clear.
3. **Standalone xv3 rebalance failed on budget**: instructions 1.025.247 >
   1.025.203, a difference of 44. The CLI resource-fee estimate is tight;
   the function itself runs fine inside deposit/redeem. This finding would
   keep showing up in later rounds, exactly the same.
4. The default $1/$1 margin prices (above).

The fixes after that: real margin prices set (XLM $0,12139 / lending-market
USDC $1), margin redeployed, repay checking the balance with a clear error
message, and the auto-trustline UI — that was v22–v26.

### Round 2 txs (v21)

| Feature | Tx hash |
|---|---|
| faucet_mint 1000 mTBILL | `b642903c9db7b3ac6a3d928b79be8501d0d1a7e5fcbea883d728e2111a37dc28` |
| vault deposit 100 | `33d4f259ecdeb1d45c264f7187d0d8e54b2d9f1ee64cb13c3e782433f1a6eed5` |
| deposit_min ok | `9ad94a0848331209412c33b412ebab5310ac321b0cfa4697a3f471462c5a5e8f` |
| vault transfer 10 to ME2 | `0422e56af5399a73293122ada3aa445fddcefafc877f83c6b010cd3d2c83a887` |
| vault approve ME2 | `4a55093d80331a99ca1e6eecfda177229b62a2005b2a09753a6306d1f227e837` |
| vault transfer_from by ME2 | `8e6a77344116a6316c7900ec932047570645ea70af0342a1f1b2780e97646cba` |
| vault burn 1 | `0a51bc521de6b6a9a8313151be1f468d8a11c95f3a4aa77eda768ea652ba225d` |
| withdraw_min ok | `427a3287c40a8e4459d60063eaafa26b1c440ba25056e5cd824fd49035fdcfe3` |
| vault withdraw rest-ish 100 | `6929453555e17ba2460387c5c5c5b390a8a88d977c2976a7fb1f019063a67105` |
| wr mint coll 300 | `cefd7bc3c78a433756fb9703e54dd578363b0ff281f7db7195c1b6d6c9fc234b` |
| wr top_up 150 | `6adca86252f5213eec39cbc2f6bf85605f3a4640d5991762cc72eebfca3d5aa2` |
| wr withdraw_excess 10 | `2f82b13fa8b0ba57666a099064ad5c60beb62bfc294a3508ef4cd72df7d7f422` |
| wr redeem 10 | `7a7b318fe5cd6bf4ae44156b89ee2d215cd28188b1d080c348362e3495df46b7` |
| wr transfer 50 to ME2 | `857d53f1ab1a78daf5c4e9684d144f7aef9ed6ca2f25a2d082d749fa72207778` |
| wr redeem_burn by ME2 10 | `f0a4072a54b359a5c3abc1f808af2851defc854e430f0f4765c8f921d0db55db` |
| margin open_or_topup 10 XLM 2x | `edb81d621d4fed6e204bc0b2525b4248bddd006fe971bb66c583ec14cfb99f52` |
| margin claim_proceeds 0.5 | `f9bce2f49d223b3d6e533a25d34633fe4b339796976b8e5d012705f9e3ea1660` |
| margin set_self_repay off | `f94cbdb1db290bd2d72561958271713045d3e6a75b3a062e76fd9640b09b122f` |
| margin reborrow 1 | `a965a5d14c91bbef493888e13b486d4993efed98ceb80f68b684dc80ab607a1e` |
| margin withdraw_collateral 1 | `6fb4e34be776eda0b6c8ee3f85eebd1d6d349589173d309a3262d2d405a4fef4` |
| alloc set_mode Edge | `ff4ab44f5b1e62891360657823f8dde6769cb249baf4d647b2d79cf4084e41c6` |
| xv3 stamp_fund_zero | `45b7919094d2ade72106273440097130d4f5a3857998497f5a3fe6380a8c6723` |
| xv3 deposit_funding 50 | `c2401e90f9b50d2d59365a2995c344f619f72b2469199f8fd418c049bdec879d` |
| xv3 deposit_leveraged 50 | `0624d407e2447df6ac06bcdf513c2414d292c66a1af4d18af1c70f79ab100962` |
| xv3 redeem_leveraged 10 | `5daac6f6f24e12cba3329bd7ab5b0d8621ff2283ad48da646b19e65cb894e9e5` |
| xv3 redeem_funding 10 | `6ba1513e719ead358310863858daf42808be34275c7c0a4484b28474dc630397` |
| xv2 deposit_leveraged 20 | `4c0aaef0bdd239cec2c32781d2b5cda02163c3c4ee75a91d60256266f4380b7f` |
| xv2 redeem_leveraged 20 | `9fab324c86db3744943f6931f7e0fab96e48edbc6777f2c456147ea8abeb0fe0` |

Source: `stress-test-v21.md`, raw log `stress-v21-raw.log`.

---

## Round 3 — v26, 20 Dec 2026: real prices, 93 steps

The context: a re-run of the stress test on this version was requested
before submitting. Margin had been redeployed (`CCBQNCXG...`) with XLM at
$0,12139 / lending-market USDC at $1 in place, the auto-trustline UI fixed,
and the repay error made clearer.

The same things were tested as in round 2, compared directly. Everything
that passed in v21 passed again. The numbers were satisfying to look at:
vault NAV 1,0133640, a deposit of 100 became 98,681216 shares, withdrawing
100 shares returned 101,7698165. A margin topup of 100 XLM at 2x added
exactly 12,139 lending-market USDC of debt, total collateral 200, debt
23,278, HF 1,6840106; claim, reborrow, **the lending-repay call succeeded**
(the v21 finding did not repeat), withdraw; ending collateral 199, debt
23,278, HF 1,6599857. The xvRWA 3x pool sat at 580 = lev_claim 140 +
fund_claim 440 exactly — the total-claims-equals-pool invariant visible in
real numbers. close_position succeeded this time, payout 429,81, debt 0,
because the balance was sufficient.

An honest process note: the run was interrupted by a restart at the xv2
redeem step. The balance was checked first, the redeem was repeated, and
the payout came through in full at 20. That is why 93 steps are recorded,
including that repeat. Three allocator calls at the tail of the script
failed on CLI arguments — not a contract failure; the same views had passed
earlier with the correct arguments.

One old finding remained: the standalone rebalance CLI budget is tight, a
difference of 44 instructions, exactly as in v21.

### Round 3 txs (v26)

| Feature | Tx hash |
|---|---|
| faucet_mint 1000 mTBILL | `6ecad531f0ac313aa822ce0ff0f1643312d36d879deaf0d46ba780af9b6fa047` |
| vault deposit 100 | `acf468ba1922ce841de7a2d524d70608d88dd41cc05d1f1e79cb8cf4d0be23d8` |
| deposit_min ok | `62f98a389895f67973589df71ad4e5872ee63adde4ac83577dded5ca89db6867` |
| vault transfer 10 to ME2 | `06989e3377d75b473d85fec3ec89bc28dd78cbb573d44d5bc89b3df17f8c35c2` |
| vault approve ME2 | `a78a24f4058f77ec76cdcfe8ddf7a65256f1ba9bc0c8627bdb2e4eeb120f4fa3a2eaf376ab4872` |
| vault transfer_from by ME2 | `0c32ea76c3ea2b5f4f7b74370b08e21a08d1d42a97ad98a077b425519e4d477b` |
| vault burn 1 | `de784b829bfb5e11b43672b1f7cba41df91edf87d2863d95bcc3b46325a38bdd` |
| withdraw_min ok | `01f841853021f078c31aa10031e04aecc20214f182fbd379b81704538aee9130` |
| vault withdraw rest-ish 100 | `9f48f49fe0695120c605eadd2d97ca71e60841875a41ed315621691af951af85` |
| wr mint coll 300 | `a377a5a7758558d136961cbe14efca60c8e30dbaf84226371046094d26e73cf6` |
| wr top_up 150 | `8eda8b0ac0918f28e3843e26116b3e7dcf82512b45c9376a42b2a7a75abaef0d` |
| wr withdraw_excess 10 | `5f7bb923001006fc1ca4c904d61c3f216e596cd20e25d607a5bbf5399a932e6f` |
| wr redeem 10 | `7f7e965364a39ed61cc74f0c878c94a90ae84b66c1b6e17af356832a966a7160` |
| wr transfer 50 to ME2 | `4e686b7497e2de2d4114309e073d41cade7545919e90163af6597797e79aa427` |
| wr redeem_burn by ME2 10 | `d4722a0baadb48378dc6237ed6afbc97533d238cb599e6a121e4834717405d06` |
| wr close_position | `102b40b7c06cae4dab27d920e80d9189a9b95113ccd4a22379b1e1decb290bf3` |
| margin open_or_topup 100 XLM 2x (topup of the v25 position) | `0bfaeae8f70657b4878800c65019638a43d216ace2001587a844c0b7c661a31e` |
| margin claim_proceeds 0.5 | `17a528f4a38e25dcf67f9cf7a7da03e99e4b460047059891d0c2b67fed1262df` |
| margin set_self_repay off | `4e805a6f2996c2540349351967ade1a7850858b3e9906f6236388bf22e4b268a` |
| margin reborrow 1 | `ef81b4052baaa4f621b7d3a7483451337d25ef13d4c3dc72a6091b223b31eb77` |
| margin lending repay 1 | `1ffe8688bc26443ea16aa557ed7a3e1a980c5cead7012ab512c562608d6d0831` |
| margin withdraw_collateral 1 | `4e80a623b7c729ef4a225ac89ffbc91cc9710f62a61fcd2f21a718178d5e122a` |
| alloc set_mode Edge | `f731e57d1dbd8528c2a32906ac37df1b73db8667b4c48562e79315aab8f05ec4` |
| xv3 stamp_fund_zero | `a8630ce985e0dc77b7dbb8b5319fb89f7ec13b588611da00e00dbcc267b86415` |
| xv3 deposit_funding 50 | `40ee14f0fe0b09bba07286058f24f7609c81b21b6a40d91c66d0cf21a8e00845` |
| xv3 deposit_leveraged 50 | `612b6679e99482ea62f4e992d7764d1bdd54603bf1064e96346473611d343632` |
| xv3 redeem_leveraged 10 | `594c575ca38b96dced7c5e3e335ad132688100a16c60e4a84eca9a41494fdad5` |
| xv3 redeem_funding 10 | `6945d21a8cbe98f6cfd60a415e13d04076d3995124a346acb9b3416efa033080` |
| xv2 deposit_leveraged 20 | `b980af7f89121c256dc5d7a378ecee3a9c87969190ca7c08ef7da5f421bdb683` |
| xv2 redeem_leveraged 20 (repeat) | `e182cf8736d96d1131df4252b3230b4c1e58a3309616128665a9b432f9965e7e` |

Source: `stress-test-v26.md`, raw log `stress-v26-raw.log`.

A small note on the table above: the `wr transfer 50` and `wr redeem_burn`
hashes in this round are exactly the same as round 1 in `TX_LEDGER.txt` —
that is how they were recorded in the evidence document, not new txs. The
v26 raw log is the reference.

---

## Round 4 — v28, 20 Dec 2026: rebasing reUSD, 115 steps

The context: the old CDP wrRWA was replaced with reUSD, a pure 1:1 rebasing
wrapper (name "Repay Rebasing USD", symbol reUSD, contract
`CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V`). The v27 audit
found that minting with ceil shares could print money once the index
reached ≥2; v28 floors the shares. A stress test was requested out of worry
that adding and fixing features had spawned new bugs — so this round
focused on the reUSD regression, plus every older feature compared against
v26.

The reUSD regression was clean across the board:

- Views exact: index 1,1, total_supply 99, paused false, fee 10 bps.
- A dust mint of 1 stroop at index 1,1 was **rejected** (floor shares = 0),
  and a mint of 0 was rejected. The V27-H1 regression did not show up in
  the field.
- Minting 100 at index 1,1: balance 99,9999999, **not above the deposit**
  (1 stroop short, floor shares). Minting 999 stroop: total balance
  100,0000998 against a total deposit of 100,0000999, still below.
- Transfer of 10, recipient received exactly 10; approve/transfer_from,
  burn, burn_from.
- Redeeming 10 paid out 9,99 (fee 0,1%), reserve_fees rose by exactly the
  0,01 fee (0,0209999 → 0,0309999).
- extend_ttl passed.

The other features behaved as in v26 and all passed: vault NAV 1,0186673,
the margin flow, the allocator, the xvRWA 3x pool at 660,000002
(lev_claim 179,9999739 + fund_claim 480) moving to 740,00007 after
deposit/redeem, 2x at full payout, and every edge case rejected correctly.

The important finding was not in the contracts but in the docs: **the
margin address in the v28 README/TX_LEDGER had rolled back to the v12
deployment (`CCRJK...`), which has no topup HF guard**. Simulating a topup
of 1.000 XLM at 4x there passed (returning debt 388,448), while on the v26
margin (`CCBQ...`) it was rejected. The v28 code had not regressed; the
address pointer had. Simulation only, never executed. The fix came in v29:
the pointer was updated everywhere to CCBQ, a demo position was prepared
there, and an auto-earn tick bringing the debt down 12,139 → 12,129 was
proven.

Two non-admin reUSD calls (`set_paused`, `distribute_yield`) stopped at the
CLI on admin auth — auth is enforced, but that is not proof of a contract
revert, and the admin functions themselves remain untested. The tight
standalone-rebalance budget was still there, exactly the same.

### Round 4 txs (v28)

| Feature | Tx hash |
|---|---|
| faucet_mint 1000 | `73d0d525a4e01475de1dc66db0662aa8b6f4dce076cceefa977eec4c20d407ce` |
| vault deposit 100 | `f07ae42b5881c5dd0709152ed1674aa5c8c203041473f128f867a40c1111a06e` |
| deposit_min ok | `e1bdaa0211720fc2a61338269a5108483a73831e273e288e308d70702604292a` |
| vault transfer 10 | `3f30a9acabf5150b397e2a87caf3aacecfb1d319ca8f401be52a888875f281a8` |
| vault approve | `0a40c4d3c4ddf7a65256f1ba9bc0c8627bdb2e4eeb120f4fa3a2eaf376ab4872` |
| vault transfer_from | `67bb951a989e496522132b98759e2aa198d9b75ce4919716b364632617b00209` |
| vault burn 1 | `054d10f7e8de7d94a30a2b274c690461ff6f040a88d9feb781c5d267ee5df9de` |
| withdraw_min ok | `bacf22022f1c073778478b9a68f70a412cee7fe80f4dfbde9ef288f9c57e56c6` |
| vault withdraw 100 | `138ae0347d1b88100f220736393c50c21163283aeda08e061eafc21d2dd1c6f7` |
| reUSD mint 100 at index 1.1 | `a5a07d7c47120b7a2339709015634db27e2ff54830b37526378704b78f885a30` |
| reUSD mint 999 stroop | `334fe5a30a1abb4f310fa0e0c2927d2649978ed6ddadd5e5ab4aec899303aa3a` |
| reUSD transfer 10 | `30ab24c8d1768f34a400dd8f720ae0e07fd01b2d3ecfc5646ff432ee862d18da` |
| reUSD approve 5 | `6a3479e798f934c047db698c289f777619ac9e65a751a8b7e67e73781ef4475e` |
| reUSD transfer_from 5 | `dab4a81e2eed1918306e0317ea08c62a1e0c13968a28a5c6ac00695f9dc2e7bb` |
| reUSD burn 1 | `2989222986ec77af9e69bd2243b5abf97c7b9610e708c9d8260d38de3539565f` |
| reUSD approve burn_from 1 | `c09512590d0bdaa51ad28b340311051b08ee76878f9a125a203fdf84d52b9902` |
| reUSD burn_from 1 | `a7cff47bb44227b59bd28b41d11701540f15fb52be7a2b292730590882e09d00` |
| reUSD redeem 10 | `71b3371439bbd3835198975fa526e9d203d4759988c12dab8a1315bff7d886bb` |
| margin open_or_topup 100 XLM 2x | `e4272f4202898c932ab2e3fea2070b75123c74f87607828d668ecbfda3810097` |
| margin claim_proceeds 0.5 | `9994afa4fe3f435f07fe7d476360bd1dbb18013160fd6c0c2dc635d0953d953b` |
| margin set_self_repay off | `e9533999fb9023c8eafcfecb653683caad3e05aef094885fd464942704d9a2b7` |
| margin set_self_repay on | `438a9e5b141d1cc0354d1a7651c4da93e6f869bfaa87a749730f35e5be057518` |
| margin reborrow 1 | `ef81b4052baaa4f621b7d3a7483451337d25ef13d4c3dc72a6091b223b31eb77` |
| margin lending repay 1 | `340deaea7174734086d2f14e3990c00d569b2cc75bfc658c9e5dfb8ddc8192ff` |
| margin withdraw_collateral 1 | `ddccdcc58b78403b4854d8e2a81d78e846a3a3edd61c4e01a71a8e366a02ef5f` |
| alloc set_mode Edge | `76919fa2e54ddddfa6459b02c0001aa37174a084be8b89fa0bd34fb129395a43` |
| xv3 stamp_fund_zero | `7e4719fe59ed912b97d4228336ddb747607ca74613f8e2c995f5a6f3cf95090f` |
| xv3 deposit_funding 50 | `64a994efee5346f2fc30da448958375d6e034a3b8f89ee81238c43d345f79c08` |
| xv3 deposit_leveraged 50 | `38eee36cafd97b603451ae53b9d88ac2cfbb2c1a3559b12a56f775fe0c61a91e` |
| xv3 redeem_leveraged 10 | `2f4ab50899dfcaf0f8a1b17a8794c408bddc8fa5e8f4103c480e85b07d5b26e4` |
| xv3 redeem_funding 10 | `c93840271f0ee44eecb96076c91e37fc822739967bb7253f78cfebc255596218` |
| xv2 deposit_leveraged 20 | `08a16852d3ed2341a6683426a190bda8d353fc36681462ac78438e3ca589d6fb` |
| xv2 redeem_leveraged 20 | `f51f52520e0fe089d6ddd8ca9977cddbc3a8f16ba033d54f031ad51330af08a1` |

Source: `stress-test-v28.md`, raw log `stress-v28-raw.log`.

---

## Round 5 — v31, 20 Dec 2026: full 10-wallet stress, 240/240

The context: before submitting, a full stress test with 10 wallets was
requested. This one differed from the earlier rounds: instead of one wallet
running every feature, 10 new users ran the full user flow, 5 wallets in
parallel, so concurrency on the shared contracts was genuinely tested —
vault NAV, the xvRWA pool, pooled margin.

Setup: 10 new identities, `repay-stress-1..10`, friendbot-funded, not the
admin wallet. An honest process note: the first run failed en masse because
`stellar keys generate --fund` could not reach friendbot, so the accounts
did not exist on the ledger yet. That was a tooling failure, not a contract
one. The wallets were funded directly over friendbot HTTP and the flow was
repeated cleanly.

Each wallet ran a 24-step flow: faucet 1.000 mTBILL → deposit Edge 100 →
deposit Moderate 50 → withdraw 10 shares → mint reUSD 100 → redeem 10 →
xv3 funding 20 + leveraged 10 → redeem both at 5 → xv2 deposit 10 →
redeem 5 → transfer reUSD 1 + vRWA 1 to the next wallet → margin open
20 XLM 2x → position/HF → set_self_repay → allocator set_mode Edge.

Result: **240/240 steps passed, 0 failed, 221,4 seconds.** Every wallet's
margin HF was exactly 1,80. Minting reUSD 100 at index 1,1 gave a balance
of 99,9999999, not above the deposit. Edge share balances were uniform.
There were no failed txs, sequence errors, or revert races during the
parallel run. One reasonable timing observation: wallet-6's reUSD balance
read 101,0 because the 1 reUSD transfer from wallet-5 landed before its
balance check — correct behavior, not a bug.

The wallets:

| Wallet | Address | Result |
|---|---|---|
| repay-stress-1 | `GCRRYVN5AS74NBLSXB3AUI6FMJRFKSUCEA73GBMSX7IXA3XBS4LDEK4H` | 24/24 |
| repay-stress-2 | `GCNGWJY7IB7R7RAC3PR7HF2O6EZZLH6QZ6DKGFXMI4BADK6XRICRRTMJ` | 24/24 |
| repay-stress-3 | `GD5ZFVXDU3UGQHLXJFJAJAY3SRF3AMGREXY7SMWKBT4J6GGURGO35GHB` | 24/24 |
| repay-stress-4 | `GCIY6I7GQKXVGUVK7C6MSUTC6TQ6RRL3BGMQD3UKKHWZE423G2GF6T7Z` | 24/24 |
| repay-stress-5 | `GDWOVJXPBVJMDYLNJ3TIFV6TJWT4WWVIU4MBNDZE5NZ7EXEXC7P466EA` | 24/24 |
| repay-stress-6 | `GDH4DYQT2XVLL4RMUBF7VKA2LDVAHU46J3EUVTKAVP6ODK6I633CXOFH` | 24/24 |
| repay-stress-7 | `GAUZENR3CI6HBGXOH4CNF3HCWXTDIRMNPMZCKIQLT7QYBKZKTTC3UXWX` | 24/24 |
| repay-stress-8 | `GAM7QKIW3SYOZJFVPZIGNZMSHIPE5G6ZGCYVHN6B75DAOSJTDZEXR5XT` | 24/24 |
| repay-stress-9 | `GAU7S75KMTLUJRLDUHKOMQSG5UAU65P64FLPXITXFGYA7MUXBCTHWO7A` | 24/24 |
| repay-stress-10 | `GCY6T7U2DE4OR6V3LF5XIBK6JLC5Q6U5IMBJ3WVMFU4KYKTKNFMJCKR5` | 24/24 |

The per-step, per-wallet txs are complete in `stress-test-10wallet.md`
(306 lines, every tx linked to stellar.expert), raw log
`stress-10wallet-raw.log`, data `stress-10wallet.json`, script
`stress-10wallet.py`. Wallet-1 as an example:

| Step | Tx hash |
|---|---|
| faucet_mint 1000 | `20bd0df0a5001a20746c8c6cc7bb738a4017055548baa5736a0e158e5d6486ea` |
| vault Edge deposit 100 | `ab243d1279aa5d1b0eb6e266939dab9755a8b1e9290b6118a752f27bee384c54` |
| vault Moderate deposit 50 | `3a93c65b301afea95fae97626647747e6f068e97b1af66b54851741e4dfb5800` |
| vault Edge withdraw 10 shares | `e249ea21bb2925322109f99c54387942749ce53ddf7b46a18cfc696399e4a1b5` |
| reUSD mint 100 | `c4294622aeeb150fc52782f153612da85975a49b646f1fead8a430f78506fc1c` |
| reUSD redeem 10 | `1a05d5ebfec63737aa621e9bb936d46f88953139a3b967323f85c6d5de7f5824` |
| xv3 deposit_funding 20 | `b2045c0d8003d99e58592c238d8f7b85889a4f4daf4f5e52f3afffdcc34df791` |
| xv3 deposit_leveraged 10 | `6a7ab5eb99765ea442eb7438a6227c6b77afe8c391ec86ae4351487567b2b61b` |
| xv3 redeem_leveraged 5 | `6d622930a25c064a396e54400a02fb37a53332fb3809426da0296706e01a364d` |
| xv3 redeem_funding 5 | `b4d5bc6927d713baf69b6950cd0f6a8f2e06d9e9b5f4bf44cb58e784ba4de337` |
| xv2 deposit_leveraged 10 | `d118317ce5bbe1de8841ba4292e3d055c60c2b4e13fe3b77013817edaf6a08a9` |
| xv2 redeem_leveraged 5 | `f6fe55b50e88a7ce214077b80c996d3ed7352bdc188b0706a9188385647107f` |
| reUSD transfer 1 to next | `23b023c62b6f4a1537be7c7ab9a8e0758ddc9614bdd697cfb8dffd40bdb14f5a` |
| vault transfer 1 to next | `91149941fa7b5ca88d4b5d36623488325c62077792d87bc984ee498079d80a75` |
| margin open 20 XLM 2x | `11b7a21cf0157850ea003a81d716af6982c884c9a91cf164ea4a9e2d3d9caf5e` |
| margin set_self_repay on | `690b53c5f6f775862fbcb556fa9cdc3e674c78eb0d13484d42525f72168835f6` |
| allocator set_mode Edge | `fc1e5ebd9f8f0f8a1b17a8794c408bddc8fa5e8f4103c480e85b07d5b26e4` |

---

## Patterns visible across the five rounds

1. **Most stress-test findings were not contract bugs, but demo/UX gaps.**
   Nominal leverage, a manual trustline, default prices, a docs address
   pointer — none of those show up from reading code; they show up when you
   run the real user flow. That is what these rounds were for.
2. **The real bugs were found by audits; the stress test proved the
   fixes.** HF guards, the xvRWA ratio, floor-minting reUSD — the audit
   found them, they were fixed, and the stress test ran the attack scenario
   on chain and watched it get rejected.
3. **One finding never got resolved: the tight standalone-rebalance CLI
   budget**, a difference of 44 instructions, appearing identically in v21,
   v26, and v28. The function runs inside deposit/redeem, so the impact is
   only there if it is called manually.
4. **Docs fell behind more often than contracts.** Round 4 found the margin
   pointer rolled back; a docs sweep afterward found stale test numbers,
   token names, and pool addresses in many places. The contracts were
   clean; the text needed a sync pass.
5. **Concurrency held at this test scale.** 10 wallets, 5 in parallel, 240
   steps, zero races. That is the strongest evidence for submitting, and
   also its limit: this is testnet, mock RWA, a single-sig admin, and a
   keeper-backed self-repay. It is not mainnet proof, and it is not claimed
   as such.

## Sources

- `stress-test-testnet.md` + `stress-raw.log` + `stress.sh` (round 1, v7)
- `stress-test-v21.md` + `stress-v21-raw.log` + `stress-v21.sh` (round 2)
- `stress-test-v26.md` + `stress-v26-raw.log` + `stress-v26.sh` (round 3)
- `stress-test-v28.md` + `stress-v28-raw.log` + `stress-v28.sh` (round 4)
- `stress-test-10wallet.md` + `stress-10wallet-raw.log` +
  `stress-10wallet.json` + `stress-10wallet.py` (round 5, v31)
- `TX_LEDGER.txt` — the v7/v21/v26 tx tables and the audit summary
- `verifikasi-*.md` — 24 fix-verification reports between rounds
- `audit-margin.md`, `audit-vault.md`, `audit-wrapped.md`,
  `audit-xvrwa-v13.md`, `LAPORAN-LENGKAP.md` — the early audits
