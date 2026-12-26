# Stress Test RepayFi v28 — Stellar Testnet, 20 Des 2026

stellar-cli tools/bin, identity utama yanami-stress2
(GDPJNVUOTTOUU2BMVP53LBHJATWW3URSMII5N5MSMNZ6NYHII5WMUWEL),
akun kedua yanami-stress untuk transfer_from/burn_from.
Alamat README/TX_LEDGER v28: Edge vault
CAJPOYZDHNRV4UAYNGFVEPLVXYDALGEADJHRWG26VPMGKXA23SWNX2RR,
reUSD CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V,
margin CCRJKJDRMTMJX45ZD4SCCSYRU67T2PCBNORZJGDTPRIGSIBFARVJQEXB,
allocator CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD,
faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4,
2xvRWA CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK,
3xvRWA CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR.
Margin v26 CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K
juga dicek untuk perbandingan topup guard (lihat temuan 1).
Log mentah stress-v28-raw.log, script stress-v28.sh. 115 langkah
tercatat; semua FAIL adalah edge yang memang harus ditolak, kecuali
xv3 rebalance standalone (temuan lama) dan dua panggilan non-admin
reUSD yang berhenti di CLI karena auth admin (temuan 2).

## Fokus regresi reUSD — lolos semua
- Views: name "Repay Rebasing USD", symbol "reUSD", decimals 7,
  index 11000000 (1,1), total_supply 99, paused false,
  reserve_fees 0,0209999, redeem_fee_bps 10, collateral mTBILL
  faucet, admin GD22NLRF... sesuai ledger.
- Mint dust 1 stroop di index 1,1 DITOLAK (floor shares = 0),
  mint 0 ditolak. Regresi V27-H1 tidak muncul di lapangan.
- Mint 100 mTBILL di index 1,1: balance 99,9999999 reUSD,
  TIDAK di atas deposit (kurang 1 stroop, floor shares).
  total_supply 99 -> 198,9999999.
- Mint 999 stroop: balance total 100,0000998 atas total deposit
  100,0000999, tetap di bawah deposit.
- Transfer 10 ke akun kedua: balance penerima persis 10.
  Approve 5, allowance 5, transfer_from 5, allowance sesudah 0.
  Burn 1, approve + burn_from 1.
- Redeem 10: payout 9,99 mTBILL (fee 0,1%), balance sisa
  73,0000995, reserve_fees naik persis fee 0,01
  (0,0209999 -> 0,0309999).
- Edge ditolak benar: redeem 0, redeem over-balance,
  transfer over-balance.
- extend_ttl lolos. paused tetap false, index tetap 1,1
  sesudah percobaan non-admin.

## Lolos on-chain (fitur lain, seperti v26)
- Faucet mint 1.000 mTBILL, balance; over-cap ditolak.
- Vault: nav 1,0186673, deposit 100 (98,1674713 share),
  balance/points, deposit_min 50, transfer 10,
  approve/allowance/transfer_from akun kedua, burn 1,
  withdraw_min 10 share -> 10,2243931, withdraw 100 share
  -> 102,2439319.
- Margin alamat README (CCRJK): price XLM $0,12139, posisi awal
  coll 100 XLM debt 12,139 HF 1,50 proceeds 12,139.
  open_or_topup 100 XLM 2x: coll 200 debt 24,278 HF 1,50
  proceeds 24,278. claim_proceeds 0,5, set_self_repay off/on
  + view, reborrow 1, repay_blend 1 sukses, withdraw 1 XLM,
  margin_views. Open 0 dan claim over-proceeds ditolak.
- Allocator: mode Edge, weights Safe/Edge, blended_apr 384 bps,
  needs_rebalance, guard_unwind, set_mode Edge + view.
- xvRWA 3x: pool 660,000002 (lev_claim 179,9999739 +
  fund_claim 480), nav/lev/fund price ~par, stamp_fund_zero 0,
  deposit_funding 50, deposit_leveraged 50, redeem_leveraged 10
  -> 9,999892, redeem_funding 10 -> 10,00004, pool akhir
  740,00007 (naik persis deposit 100 - redeem 20).
  2x: pool 400, deposit 20, redeem 20 payout penuh.

## Edge ditolak benar
Faucet over cap; vault deposit 0/over, deposit_min deadline
lewat + min-out, withdraw_min min-out, withdraw over;
reUSD mint dust 1 stroop, mint 0, redeem 0/over, transfer over;
margin open 0, claim over; xvRWA deposit lewat rasio,
deposit 0, redeem min-out. Topup 4x di margin v26 (CCBQ)
ditolak simulasi (HF guard) seperti v26.

## Gagal / temuan lapangan
1. PENTING — alamat margin di README/TX_LEDGER v28 (CCRJK,
   deployment v12) TIDAK punya topup HF guard: simulasi
   open_or_topup 1.000 XLM 4x di CCRJK LOLOS (return debt
   388,448), sedangkan simulasi yang sama di margin v26
   (CCBQ, deployment v25) DITOLAK. Kode v28 tidak regresi;
   pointer alamat di docs v28 mundur ke deployment lama
   sebelum fix V12-H1 (v14) dan sebelum redeploy v25.
   Samakan README/TX_LEDGER/frontend ke CCBQ sebelum submit,
   atau demo dari alamat README akan menunjukkan guard yang
   sudah diperbaiki itu tidak ada. Simulasi saja, tidak
   dieksekusi, posisi tidak berubah oleh langkah ini.
2. set_paused dan distribute_yield dari non-admin berhenti di
   CLI ("Missing signing key" admin) sebelum submit — auth
   admin ter-enforce, tapi ini bukan bukti revert kontrak;
   pause mint dan distribute_yield sendiri tidak diuji
   (butuh admin), sama seperti admin functions lain.
3. xv3 rebalance standalone masih gagal budget exceeded_limit
   — sama persis v21/v26, resource estimation CLI mepet;
   fungsi jalan di dalam deposit/redeem.

## Perbandingan v26
Semua yang lolos di v26 lolos lagi di v28 (vault, margin flow,
allocator, xvRWA 2x/3x, edge). wrRWA CDP lama diganti reUSD
rebasing: mint/redeem/transfer/approve/burn semua jalan,
balance mint tidak pernah di atas deposit di index 1,1,
dust ditolak. Satu regresi baru bukan di kontrak tapi di
docs: alamat margin README/TX_LEDGER v28 mundur ke CCRJK
(v12, tanpa topup guard) dari CCBQ (v25/v26, guard terbukti).
Rebalance standalone budget tetap satu-satunya kegagalan
fungsional lama.

## Tidak diuji
Admin/oracle (accrue_yield, distribute_yield sebagai admin,
set_paused sebagai admin, set_price, liquidate, deploy_sleeve,
withdraw_reserve, rotate_admin, repay_from_yield, apply_pnl),
reset_epoch (butuh floor), auto-trustline UI (browser
Freighter), pool Soroswap/Blend reUSD (sudah diverifikasi
di verifikasi-v28, tidak diulang di stress ini).
