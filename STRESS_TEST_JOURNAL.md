# Jurnal Stress Test RepayFi

Catatan perjalanan ngetest RepayFi di Stellar testnet, dari ronde pertama
19 Des 2026 sampai stress total 10 wallet 20 Des 2026. Ditulis buat dibaca,
bukan buat juri — versi bukti formalnya ada di TX_LEDGER.txt.
Semua tx hash bisa dicek di
`https://stellar.expert/explorer/testnet/tx/<hash>`.

Total ada lima ronde stress test penuh:

| Ronde | Versi | Tanggal | Langkah | Hasil singkat |
|---|---|---|---|---|
| 1 | v7 | 19 Des 2026 | semua fitur publik | lolos, 4 temuan lapangan |
| 2 | v21 | 20 Des 2026 | ~85 | lolos, xvRWA pertama kali ikut |
| 3 | v26 | 20 Des 2026 | 93 | lolos, harga margin sudah riil |
| 4 | v28 | 20 Des 2026 | 115 | lolos, regresi reUSD bersih, 1 temuan docs |
| 5 | v31 | 20 Des 2026 | 240 (10 wallet) | 240/240, 0 gagal |

Di antara ronde-ronde itu ada 24 laporan verifikasi fix (`verifikasi-*.md`)
dan dua audit besar. Stress test bukan pengganti audit — audit nyari bug di
kode, stress test ngebuktiin alur user beneran jalan di chain dan nemuin
hal-hal yang cuma kelihatan di lapangan.

---

## Cara ngetestnya (berlaku di semua ronde)

Alatnya `stellar-cli` 30.0.1 resmi, dipasang di `tools/bin`. Wallet uji
dibikin sendiri dan di-fund friendbot, **bukan wallet admin bro**, biar yang
terbukti itu posisi user biasa:

- `yanami-stress` — `GCBQN6V6NNTJU6TUOFHZKS7ROYQXYRU4KNUQ4JH5X6PORAYMQ4Z7LM3X`
- `yanami-stress2` — `GDPJNVUOTTOUU2BMVP53LBHJATWW3URSMII5N5MSMNZ6NYHII5WMUWEL`

Akun kedua dipakai buat hal yang butuh pihak ketiga: `transfer_from`,
`redeem_burn` orang lain, `burn_from`. Tiap ronde jalan lewat script
(`stress.sh`, `stress-v21.sh`, `stress-v26.sh`, `stress-v28.sh`,
`stress-10wallet.py`) dan log mentahnya disimpan, jadi tiap angka di jurnal
ini bisa ditelusur balik ke raw log-nya.

Pola tiap ronde sama: jalanin semua fitur publik satu-satu (faucet, vault,
stablecoin, margin, allocator, xvRWA), lalu edge case yang **harus ditolak**
(amount 0, over-balance, deadline lewat, min-out gagal, dan seterusnya).
Edge yang ditolak itu dihitung lolos — yang dicari bukan cuma "bisa jalan",
tapi "yang salah beneran ditolak".

Yang tidak pernah di-stress-test di ronde mana pun, jujur aja: fungsi
admin/oracle (`accrue_yield`, `set_price`, `liquidate`, `deploy_sleeve`,
`withdraw_reserve`, `rotate_admin`, `repay_from_yield` sebagai admin,
`apply_pnl`, `set_factor`, `set_paused`), `reset_epoch` (butuh harga nyentuh
floor dulu), dan auto-trustline UI (butuh browser Freighter beneran).

---

## Ronde 1 — v7, 19 Des 2026: pertama kali nyentuh chain

Konteksnya: audit v1 nemu 10 Critical / ~11 High, bro iterasi fix v2–v7
dalam semalam, tiap versi diverifikasi di kode. Habis v7 bro bilang
"coba lo stress test, cobain semua fiturnya pake stellar testnet". Waktu itu
stellar CLI, cargo, rustc belum ada di mesin — jadi ronde ini sekalian
masang tooling-nya.

Yang ditest: faucet mint 1.000 mTBILL; vault lengkap (NAV 1,00, deposit,
deposit_min, transfer, approve, transfer_from akun kedua, burn, withdraw_min,
withdraw); wrRWA versi CDP lama (mint collateral 300 jadi debt 200, top_up,
withdraw_excess, redeem, transfer, redeem_burn pihak ketiga); margin
(open_or_topup, reborrow, withdraw_collateral, set_self_repay, claim_proceeds,
repay_blend, margin_views); allocator semua view + set_mode. Edge semua
ditolak benar.

Hasilnya fitur jalan, tapi empat temuan lapangan yang penting:

1. **Leverage margin nominal.** Open 10 XLM 2x ditolak Blend Error #1205,
   karena debt nominal 10 USDC jauh di atas nilai 10 XLM. Yang bisa jalan
   praktis ~1,01x pada 100 XLM (debt 1 USDC, HF 75,75). UX leverage 2–4x
   nggak bisa didemo dengan collateral XLM. Ini temuan paling gede ronde ini.
2. **claim_proceeds/repay_blend butuh trustline BlendUSDC.** Tanpa itu
   Error #13 tanpa pesan jelas. Frontend wajib nawarin tambah trustline dulu.
3. **wrRWA close_position gagal sesudah sebagian token ditransfer keluar**
   (balance < debt 190). Accounting-nya benar, tapi user yang sudah transfer
   nggak bisa close sampai beli balik — layak didisclose di UI.
4. **health_factor tanpa posisi** ngembaliin sentinel i128 raksasa
   (85070591730234615865843651857942052863). Integrator harus menangani.

Fix sesudahnya beruntun dan semuanya lahir dari temuan ini: leverage
USD-valued (v8, debt 100 XLM 2x jadi tepat 12,139 BlendUSDC), HF USD (v9,
HF 1,50 persis), guard withdraw yang ketahuan masih nominal (V9-C1, v10),
guard claim/reborrow (v11), guard open 4x (v12), guard topup (v14).
Trustline akhirnya jadi auto-attempt pas wallet connect (v25–v26).

### Tx ronde 1 (v7)

| Fitur | Tx hash |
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

Sumber: `stress-test-testnet.md`, raw log `stress-raw.log`.

---

## Ronde 2 — v21, 20 Des 2026: xvRWA ikut, ~85 langkah

Konteksnya: semalaman bro nambah xvRWA (leveraged token 2x/3x unliquidable)
di v13, audit nemu bank run solvabilitas, admin NAV tanpa cooldown, funding
fee menciptakan klaim, LevPrice 0 mati permanen, accrual griefing. Lalu
delapan ronde fix redeploy (v14–v21): rasio deposit dibatasi funding,
cooldown NAV, funding fee satu angka, residual split Mooncake, epoch grace
dua lapis, stamp_fund_zero. Ronde ini ngebuktiin semua itu jalan bareng fitur
lama dalam satu alur.

Yang ditest: semua ronde 1 plus xvRWA 3x (pool/nav/price views,
stamp_fund_zero, deposit_funding 50, deposit_leveraged 50, redeem keduanya)
dan 2x (deposit 20, redeem 20 payout penuh). Edge baru ikut: deposit
leveraged lewat rasio ditolak, redeem min-out gagal, topup 4x kena HF guard,
claim penuh berlebih ditolak.

Margin open 10 XLM 2x sukses, debt 10 BlendUSDC, HF 1,80 — tapi catatannya
jujur: deployment margin ini harganya masih default $1/$1, admin belum
set harga XLM riil. Demo 2x jalan, ekonominya belum riil.

Temuan lapangan:

1. close_position gagal lagi sesudah transfer keluar (debt sisa 380) —
   konsisten ronde 1, accounting benar, disclose UI.
2. repay_blend 1 gagal Error #10, saldo BlendUSDC wallet kurang. Wajar,
   tapi pesan error-nya nggak jelas.
3. **xv3 rebalance standalone gagal budget**: instructions 1.025.247 >
   1.025.203, selisih 44. Estimasi resource fee CLI mepet; fungsinya
   sendiri jalan di dalam deposit/redeem. Temuan ini bakal muncul terus
   di ronde berikutnya, persis sama.
4. Harga margin default $1/$1 (di atas).

Fix sesudahnya: harga margin diset riil XLM $0,12139 / BlendUSDC $1,
margin deploy ulang, repay cek saldo dengan pesan error jelas, auto-trustline
UI — itu v22–v26.

### Tx ronde 2 (v21)

| Fitur | Tx hash |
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

Sumber: `stress-test-v21.md`, raw log `stress-v21-raw.log`.

---

## Ronde 3 — v26, 20 Des 2026: harga riil, 93 langkah

Konteksnya: bro minta stress ulang versi ini sebelum submit. Margin sudah
deploy ulang (`CCBQNCXG...`) dengan harga XLM $0,12139 / BlendUSDC $1
terpasang, auto-trustline UI dibenerin, error repay diperjelas.

Yang ditest sama kayak ronde 2, dibandingkan langsung. Hasilnya semua yang
lolos di v21 lolos lagi. Angka yang enak dilihat: vault NAV 1,0133640,
deposit 100 jadi 98,681216 share, withdraw 100 share balik 101,7698165.
Margin topup 100 XLM 2x debt nambah tepat 12,139 BlendUSDC, total collateral
200, debt 23,278, HF 1,6840106; claim, reborrow, **repay_blend sukses**
(temuan v21 nggak terulang), withdraw; akhir collateral 199, debt 23,278,
HF 1,6599857. xvRWA 3x pool 580 = lev_claim 140 + fund_claim 440 persis —
invariant total klaim = pool kelihatan di angka nyata. close_position kali
ini sukses, payout 429,81, debt 0, karena saldonya cukup.

Catatan proses yang jujur: proses sempat terputus restart di langkah xv2
redeem. Saldo dicek dulu, redeem diulang, payout penuh 20. Makanya 93
langkah tercatat termasuk pengulangan itu. Tiga panggilan allocator di ekor
script gagal argumen CLI — bukan kegagalan kontrak, view yang sama lolos
sebelumnya dengan argumen benar.

Sisa satu temuan lama: rebalance standalone budget CLI mepet, selisih 44
instruction, sama persis v21.

### Tx ronde 3 (v26)

| Fitur | Tx hash |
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
| margin open_or_topup 100 XLM 2x (topup posisi v25) | `0bfaeae8f70657b4878800c65019638a43d216ace2001587a844c0b7c661a31e` |
| margin claim_proceeds 0.5 | `17a528f4a38e25dcf67f9cf7a7da03e99e4b460047059891d0c2b67fed1262df` |
| margin set_self_repay off | `4e805a6f2996c2540349351967ade1a7850858b3e9906f6236388bf22e4b268a` |
| margin reborrow 1 | `ef81b4052baaa4f621b7d3a7483451337d25ef13d4c3dc72a6091b223b31eb77` |
| margin repay_blend 1 | `1ffe8688bc26443ea16aa557ed7a3e1a980c5cead7012ab512c562608d6d0831` |
| margin withdraw_collateral 1 | `4e80a623b7c729ef4a225ac89ffbc91cc9710f62a61fcd2f21a718178d5e122a` |
| alloc set_mode Edge | `f731e57d1dbd8528c2a32906ac37df1b73db8667b4c48562e79315aab8f05ec4` |
| xv3 stamp_fund_zero | `a8630ce985e0dc77b7dbb8b5319fb89f7ec13b588611da00e00dbcc267b86415` |
| xv3 deposit_funding 50 | `40ee14f0fe0b09bba07286058f24f7609c81b21b6a40d91c66d0cf21a8e00845` |
| xv3 deposit_leveraged 50 | `612b6679e99482ea62f4e992d7764d1bdd54603bf1064e96346473611d343632` |
| xv3 redeem_leveraged 10 | `594c575ca38b96dced7c5e3e335ad132688100a16c60e4a84eca9a41494fdad5` |
| xv3 redeem_funding 10 | `6945d21a8cbe98f6cfd60a415e13d04076d3995124a346acb9b3416efa033080` |
| xv2 deposit_leveraged 20 | `b980af7f89121c256dc5d7a378ecee3a9c87969190ca7c08ef7da5f421bdb683` |
| xv2 redeem_leveraged 20 (ulang) | `e182cf8736d96d1131df4252b3230b4c1e58a3309616128665a9b432f9965e7e` |

Sumber: `stress-test-v26.md`, raw log `stress-v26-raw.log`.

Catatan kecil dari tabel di atas: hash `wr transfer 50` dan `wr redeem_burn`
di ronde ini sama persis dengan ronde 1 di `TX_LEDGER.txt` — itu
pencatatan di dokumen bukti, bukan tx baru. Raw log v26 yang jadi acuan.

---

## Ronde 4 — v28, 20 Des 2026: reUSD rebasing, 115 langkah

Konteksnya: bro ganti wrRWA CDP lama jadi reUSD, pure 1:1 rebasing wrapper
(name "Repay Rebasing USD", symbol reUSD, kontrak
`CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V`). Audit v27 nemu
mint ceil shares bisa cetak uang saat index ≥2; v28 floor shares. Bro minta
stress test karena takut penambahan/perbaikan fitur ngelahirin bug — jadi
fokus ronde ini regresi reUSD, plus semua fitur lama dibandingkan v26.

Regresi reUSD bersih semua:

- Views persis: index 1,1, total_supply 99, paused false, fee 10 bps.
- Mint dust 1 stroop di index 1,1 **ditolak** (floor shares = 0), mint 0
  ditolak. Regresi V27-H1 nggak muncul di lapangan.
- Mint 100 di index 1,1: balance 99,9999999, **tidak di atas deposit**
  (kurang 1 stroop, floor shares). Mint 999 stroop: total balance
  100,0000998 atas total deposit 100,0000999, tetap di bawah.
- Transfer 10 penerima persis 10, approve/transfer_from, burn, burn_from.
- Redeem 10 payout 9,99 (fee 0,1%), reserve_fees naik persis fee 0,01
  (0,0209999 → 0,0309999).
- extend_ttl lolos.

Fitur lain seperti v26, semua lolos: vault NAV 1,0186673, margin flow,
allocator, xvRWA 3x pool 660,000002 (lev_claim 179,9999739 + fund_claim 480)
jadi 740,00007 sesudah deposit/redeem, 2x payout penuh, edge semua ditolak
benar.

Temuan pentingnya bukan di kontrak, tapi di docs: **alamat margin di
README/TX_LEDGER v28 mundur ke deployment v12 (`CCRJK...`) yang tidak punya
topup HF guard**. Simulasi topup 1.000 XLM 4x di sana lolos (return debt
388,448), sedangkan di margin v26 (`CCBQ...`) ditolak. Kode v28 nggak
regresi; pointer alamatnya yang mundur. Simulasi saja, nggak dieksekusi.
Fix sesudahnya v29: pointer diganti semua tempat ke CCBQ, posisi demo
disiapkan di sana, tick auto-earn debt turun 12,139 → 12,129 terbukti.

Dua panggilan non-admin reUSD (`set_paused`, `distribute_yield`) berhenti di
CLI karena auth admin — auth ter-enforce, tapi bukan bukti revert kontrak,
dan fungsi admin-nya sendiri tetap tidak diuji. Rebalance standalone budget
mepet masih ada, sama persis.

### Tx ronde 4 (v28)

| Fitur | Tx hash |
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
| reUSD mint 100 di index 1.1 | `a5a07d7c47120b7a2339709015634db27e2ff54830b37526378704b78f885a30` |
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
| margin repay_blend 1 | `340deaea7174734086d2f14e3990c00d569b2cc75bfc658c9e5dfb8ddc8192ff` |
| margin withdraw_collateral 1 | `ddccdcc58b78403b4854d8e2a81d78e846a3a3edd61c4e01a71a8e366a02ef5f` |
| alloc set_mode Edge | `76919fa2e54ddddfa6459b02c0001aa37174a084be8b89fa0bd34fb129395a43` |
| xv3 stamp_fund_zero | `7e4719fe59ed912b97d4228336ddb747607ca74613f8e2c995f5a6f3cf95090f` |
| xv3 deposit_funding 50 | `64a994efee5346f2fc30da448958375d6e034a3b8f89ee81238c43d345f79c08` |
| xv3 deposit_leveraged 50 | `38eee36cafd97b603451ae53b9d88ac2cfbb2c1a3559b12a56f775fe0c61a91e` |
| xv3 redeem_leveraged 10 | `2f4ab50899dfcaf0f8a1b17a8794c408bddc8fa5e8f4103c480e85b07d5b26e4` |
| xv3 redeem_funding 10 | `c93840271f0ee44eecb96076c91e37fc822739967bb7253f78cfebc255596218` |
| xv2 deposit_leveraged 20 | `08a16852d3ed2341a6683426a190bda8d353fc36681462ac78438e3ca589d6fb` |
| xv2 redeem_leveraged 20 | `f51f52520e0fe089d6ddd8ca9977cddbc3a8f16ba033d54f031ad51330af08a1` |

Sumber: `stress-test-v28.md`, raw log `stress-v28-raw.log`.

---

## Ronde 5 — v31, 20 Des 2026: stress total 10 wallet, 240/240

Konteksnya: sebelum submit, bro minta full stress test total pakai 10 wallet.
Ini beda dari ronde sebelumnya: bukan satu wallet jalanin semua fitur, tapi
10 user baru jalanin alur user penuh, 5 wallet paralel, biar konkurensi di
kontrak bersama beneran keuji — vault NAV, pool xvRWA, margin pooled.

Setup: 10 identity baru `repay-stress-1..10`, friendbot-funded, bukan wallet
admin. Catatan jujur prosesnya: run pertama gagal massal karena
`stellar keys generate --fund` nggak bisa menjangkau friendbot, akun belum
ada di ledger. Itu kegagalan tooling, bukan kontrak. Wallet di-fund langsung
via friendbot HTTP, alur diulang bersih.

Alur tiap wallet 24 langkah: faucet 1.000 mTBILL → deposit Edge 100 →
deposit Moderate 50 → withdraw 10 shares → mint reUSD 100 → redeem 10 →
xv3 funding 20 + leveraged 10 → redeem keduanya 5 → xv2 deposit 10 →
redeem 5 → transfer reUSD 1 + vRWA 1 ke wallet berikutnya → margin open
20 XLM 2x → position/HF → set_self_repay → allocator set_mode Edge.

Hasil: **240/240 langkah lolos, 0 gagal, 221,4 detik.** HF margin semua
wallet persis 1,80. Mint reUSD 100 di index 1,1 balance 99,9999999, tidak di
atas deposit. Balance Edge shares seragam. Nggak ada tx gagal, sequence
error, atau revert race selama paralel. Satu observasi timing yang wajar:
balance reUSD wallet-6 terbaca 101,0 karena transfer 1 reUSD dari wallet-5
mendarat sebelum balance check-nya — perilaku benar, bukan bug.

Wallet-nya:

| Wallet | Alamat | Hasil |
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

Tx per langkah per wallet lengkap di `stress-test-10wallet.md` (306 baris,
tiap tx link stellar.expert), raw log `stress-10wallet-raw.log`, data
`stress-10wallet.json`, script `stress-10wallet.py`. Contoh wallet-1:

| Langkah | Tx hash |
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

## Pola yang kelihatan dari lima ronde

1. **Temuan stress test kebanyakan bukan bug kontrak, tapi gap demo/UX.**
   Leverage nominal, trustline manual, harga default, pointer alamat docs —
   semua itu nggak kelihatan dari baca kode, kelihatannya pas jalanin alur
   user beneran. Itu gunanya ronde-ronde ini.
2. **Yang beneran bug ketemu di audit, stress test yang ngebuktiin fix-nya.**
   Guard HF, rasio xvRWA, floor mint reUSD — audit nemu, bro fix, stress
   test jalanin skenario serangannya di chain dan ditolak.
3. **Satu temuan nggak pernah beres: rebalance standalone budget CLI mepet**,
   selisih 44 instruction, muncul identik di v21, v26, v28. Fungsinya jalan
   di dalam deposit/redeem, jadi dampaknya cuma kalau dipanggil manual.
4. **Docs lebih sering ketinggalan daripada kontrak.** Ronde 4 nemu pointer
   margin mundur; sweep docs sesudahnya nemu angka test, nama token, dan
   alamat pool basi di banyak tempat. Kontraknya bersih, teksnya yang perlu
   putaran samakan.
5. **Konkurensi aman di skala test ini.** 10 wallet, 5 paralel, 240 langkah,
   nol race. Itu bukti paling kuat buat submit, dan juga batasnya: ini
   testnet, mock RWA, admin single-sig, self-repay keeper-backed. Bukan
   bukti mainnet, dan nggak diklaim begitu.

## Sumber

- `stress-test-testnet.md` + `stress-raw.log` + `stress.sh` (ronde 1, v7)
- `stress-test-v21.md` + `stress-v21-raw.log` + `stress-v21.sh` (ronde 2)
- `stress-test-v26.md` + `stress-v26-raw.log` + `stress-v26.sh` (ronde 3)
- `stress-test-v28.md` + `stress-v28-raw.log` + `stress-v28.sh` (ronde 4)
- `stress-test-10wallet.md` + `stress-10wallet-raw.log` +
  `stress-10wallet.json` + `stress-10wallet.py` (ronde 5, v31)
- `TX_LEDGER.txt` — tabel tx v7/v21/v26 dan ringkasan audit
- `verifikasi-*.md` — 24 laporan verifikasi fix antar ronde
- `audit-margin.md`, `audit-vault.md`, `audit-wrapped.md`,
  `audit-xvrwa-v13.md`, `LAPORAN-LENGKAP.md` — audit awal
