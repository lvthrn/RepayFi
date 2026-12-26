# RepayFi v31 — Stress Test Total 10 Wallet

Tanggal: 20 Dec 2026 WIB. 10 wallet testnet baru `repay-stress-1..10`, friendbot-funded, bukan wallet admin. Alur per wallet 24 langkah, dijalankan 5 wallet paralel (konkurensi nyata di kontrak bersama), total 221.4 detik.

**Hasil: 240/240 langkah lolos, 0 gagal.**

Kontrak v31: Edge vault `CAJPOYZDHNRV4UAYNGFVEPLVXYDALGEADJHRWG26VPMGKXA23SWNX2RR`, Moderate `CDPDIQ6TRTHSSTUQQMFFLBCPWM5QOUGBTXWGYUNIDCCAXAHVFYL2U24Y`, margin `CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K`, faucet `CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4`, reUSD `CC56BHJWQF3ACSV2Y4DCF4VCAHMGZVHWOAZGTVB4YAA25ZYAVN6KN32V`, 2xvRWA `CAYG6E4GHGS6GAAJ7XS7FC4AGPKWCQR76O3EMZB2RST2MNCKON4QFIPK`, 3xvRWA `CBD5OMMVGTWULVVATJNJZJVVVNNBRC535KGJHQURAH2BC722HX3NMPJR`, allocator `CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD`.

Alur tiap wallet: faucet_mint 1000 mTBILL → deposit Edge 100 → deposit Moderate 50 → withdraw 10 shares → mint reUSD 100 → redeem 10 → xv3 deposit_funding 20 + deposit_leveraged 10 → redeem keduanya 5 → xv2 deposit 10 → redeem 5 → transfer reUSD 1 + vRWA 1 ke wallet berikutnya → margin open 20 XLM 2x → position/HF → set_self_repay → allocator set_mode Edge.

Catatan run pertama: `stellar keys generate --fund` gagal fund (friendbot via CLI tidak terjangkau, akun belum ada di ledger) sehingga langkah pertama gagal massal; itu kegagalan tooling, bukan kontrak. Wallet difund langsung via friendbot HTTP, lalu alur penuh diulang bersih 240/240.

Konkurensi/race: tidak ada tx gagal, tidak ada sequence error, tidak ada revert karena race di vault NAV / pool xvRWA / margin pooled selama 5 wallet paralel. Satu observasi timing: balance reUSD wallet-6 terbaca 101,0 (bukan 99,9999999 seperti lain) karena transfer 1 reUSD dari wallet-5 mendarat sebelum balance check wallet-6 — perilaku benar, bukan bug. HF semua wallet persis 1,80 (18000000). Balance Edge shares seragam 97,7993393/2, reUSD mint 100 di index 1,1 balance 99,9999999 tidak di atas deposit.


## repay-stress-1 — `GCRRYVN5AS74NBLSXB3AUI6FMJRFKSUCEA73GBMSX7IXA3XBS4LDEK4H` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [20bd0df0a500…](https://stellar.expert/explorer/testnet/tx/20bd0df0a5001a20746c8c6cc7bb738a4017055548baa5736a0e158e5d6486ea) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [ab243d1279aa…](https://stellar.expert/explorer/testnet/tx/ab243d1279aa5d1b0eb6e266939dab9755a8b1e9290b6118a752f27bee384c54) | 977993393 |
| vault Edge balance | ✅ | — (view) | 977993393 |
| vault Moderate deposit 50 | ✅ | [3a93c65b301a…](https://stellar.expert/explorer/testnet/tx/3a93c65b301afea95fae97626647747e6f068e97b1af66b54851741e4dfb5800) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [e249ea21bb29…](https://stellar.expert/explorer/testnet/tx/e249ea21bb2925322109f99c54387942749ce53ddf7b46a18cfc696399e4a1b5) | 102250179 |
| reUSD mint 100 | ✅ | [c4294622aeeb…](https://stellar.expert/explorer/testnet/tx/c4294622aeeb150fc52782f153612da85975a49b646f1fead8a430f78506fc1c) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [1a05d5ebfec6…](https://stellar.expert/explorer/testnet/tx/1a05d5ebfec63737aa621e9bb936d46f88953139a3b967323f85c6d5de7f5824) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [b2045c0d8003…](https://stellar.expert/explorer/testnet/tx/b2045c0d8003d99e58592c238d8f7b85889a4f4daf4f5e52f3afffdcc34df791) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [6a7ab5eb9976…](https://stellar.expert/explorer/testnet/tx/6a7ab5eb99765ea442eb7438a6227c6b77afe8c391ec86ae4351487567b2b61b) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [6d622930a25c…](https://stellar.expert/explorer/testnet/tx/6d622930a25c064a396e54400a02fb37a53332fb3809426da0296706e01a364d) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [b4d5bc6927d7…](https://stellar.expert/explorer/testnet/tx/b4d5bc6927d713baf69b6950cd0f6a8f2e06d9e9b5f4bf44cb58e784ba4de337) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [d118317ce5bb…](https://stellar.expert/explorer/testnet/tx/d118317ce5bbe1de8841ba4292e3d055c60c2b4e13fe3b77013817edaf6a08a9) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [f6fe55b50e88…](https://stellar.expert/explorer/testnet/tx/f6fe55b50e888a7ce214077b80c996d3ed7352bdc188b0706a9188385647107f) | 50000000 |
| reUSD transfer 1 to next | ✅ | [23b023c62b6f…](https://stellar.expert/explorer/testnet/tx/23b023c62b6f4a1537be7c7ab9a8e0758ddc9614bdd697cfb8dffd40bdb14f5a) |  |
| vault transfer 1 to next | ✅ | [91149941fa7b…](https://stellar.expert/explorer/testnet/tx/91149941fa7b5ca88d4b5d36623488325c62077792d87bc984ee498079d80a75) |  |
| margin open 20 XLM 2x | ✅ | [11b7a21cf015…](https://stellar.expert/explorer/testnet/tx/11b7a21cf0157850ea003a81d716af6982c884c9a91cf164ea4a9e2d3d9caf5e) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [690b53c5f6f7…](https://stellar.expert/explorer/testnet/tx/690b53c5f6f775862fbcb556fa9cdc3e674c78eb0d13484d42525f72168835f6) |  |
| allocator set_mode Edge | ✅ | [fc1e5ebd9f8f…](https://stellar.expert/explorer/testnet/tx/fc1e5ebd9f8f0f8f5ee08b7821e30b73feb1f182de29c9f855dc6e90a35221cb) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-2 — `GCNGWJY7IB7R7RAC3PR7HF2O6EZZLH6QZ6DKGFXMI4BADK6XRICRRTMJ` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [37c032150fa9…](https://stellar.expert/explorer/testnet/tx/37c032150fa9e5e634da647b8cd1ec84ad524def02cf3d9236fd43e2aa8b067f) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [217a9f2f8eb6…](https://stellar.expert/explorer/testnet/tx/217a9f2f8eb6985e7a5c10f14f5ee5284a5df6c2c8a28e39ebae0457abb655e4) | 977993393 |
| vault Edge balance | ✅ | — (view) | 977993393 |
| vault Moderate deposit 50 | ✅ | [7bf0773096bc…](https://stellar.expert/explorer/testnet/tx/7bf0773096bc660edaf63fb4ed0379b4d4c796cb89431adec4a95b66be321183) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [7d87a7aaee18…](https://stellar.expert/explorer/testnet/tx/7d87a7aaee185e3366ab3ecb0be622777089e4a5c974bf2ad55c16e7201c863d) | 102250179 |
| reUSD mint 100 | ✅ | [52c550e6f6bc…](https://stellar.expert/explorer/testnet/tx/52c550e6f6bcce88a71e35960118676f2bece82e104368d3b1d694a58a027994) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [347360f280e4…](https://stellar.expert/explorer/testnet/tx/347360f280e4fe6abc8312ddf583b8990aa103c852b379c6bea2441877a37b8c) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [76aeba420a0f…](https://stellar.expert/explorer/testnet/tx/76aeba420a0f00f0dc3985e88910399ab4865c6fe2996c3d6fcf2378267a37b2) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [7d669d98c37b…](https://stellar.expert/explorer/testnet/tx/7d669d98c37b90eef50de5c5d7f5a8c4d2e5a0dc5154523cdfbb9902445fd6f0) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [b239dd90759d…](https://stellar.expert/explorer/testnet/tx/b239dd90759d3cc3e6a6e5c7ec6ff2312675043ee9c1ebeac5159e16522a4917) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [fca96e6f5c8f…](https://stellar.expert/explorer/testnet/tx/fca96e6f5c8fcff241161103f99fb87abd1d4648252a0765524610c09dc769b1) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [010658ef1d16…](https://stellar.expert/explorer/testnet/tx/010658ef1d165764f438ec821676b5d67380d0b1eb356ff0d5ae3e2a98edd6d7) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [dfdc107c849d…](https://stellar.expert/explorer/testnet/tx/dfdc107c849deb117ff5d5f8f7c8bd0da5d168a4278d7b5ca20dc617cd866523) | 50000000 |
| reUSD transfer 1 to next | ✅ | [e69024027c06…](https://stellar.expert/explorer/testnet/tx/e69024027c064baadf5cb107072f558bb6ff02fa179660dcbb55cc934d1f6023) |  |
| vault transfer 1 to next | ✅ | [5ba677f7db30…](https://stellar.expert/explorer/testnet/tx/5ba677f7db308931fdfdfe194c6b8cdd2ace64676bf8a4f6a58918f3cc481ec3) |  |
| margin open 20 XLM 2x | ✅ | [e359d7a37585…](https://stellar.expert/explorer/testnet/tx/e359d7a375859c258d4505c4018e35272061a8d93cbf22c80f6e5b74174d7331) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [d0031748540c…](https://stellar.expert/explorer/testnet/tx/d0031748540c4d5169ee285b9cebc8ba8498e1955b6b64e078bed7320b70a061) |  |
| allocator set_mode Edge | ✅ | [911ea814c0aa…](https://stellar.expert/explorer/testnet/tx/911ea814c0aa689534df80833c721c8865e01f081821535a1455f1a0aa543dde) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-3 — `GD5ZFVXDU3UGQHLXJFJAJAY3SRF3AMGREXY7SMWKBT4J6GGURGO35GHB` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [a586e12890bb…](https://stellar.expert/explorer/testnet/tx/a586e12890bb8b3b42cc71298dbf85be7d811b83c44affd3bdc5216fe12b5cee) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [49b18cd2a5b5…](https://stellar.expert/explorer/testnet/tx/49b18cd2a5b5160708d95f05d331180f8dec414f89d855f0cea58bf4273ef8bf) | 977993393 |
| vault Edge balance | ✅ | — (view) | 977993393 |
| vault Moderate deposit 50 | ✅ | [1f0b7c8ecf8b…](https://stellar.expert/explorer/testnet/tx/1f0b7c8ecf8b5b98318aee268511b6ce299a32ccbcebcfa49146c30c13f60790) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [5ef25a118c36…](https://stellar.expert/explorer/testnet/tx/5ef25a118c36f812c97a76036cb33a3e7e5e0fddf63f60ae0aab9d685aa69364) | 102250179 |
| reUSD mint 100 | ✅ | [470bba2dab67…](https://stellar.expert/explorer/testnet/tx/470bba2dab67125165c2ea3c6721c6ec52a6ae850c97c9874db635a6743b30e5) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [0f9efa733bca…](https://stellar.expert/explorer/testnet/tx/0f9efa733bca0119e1772b52b22103fd4947bd0ee2c9c6286d50346ad971841a) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [d23db74be7cb…](https://stellar.expert/explorer/testnet/tx/d23db74be7cb4823b4042d50c0a0298fcfb7f497f86969e0d5b42a112405df1e) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [877612f81cb6…](https://stellar.expert/explorer/testnet/tx/877612f81cb66de7e63efc7acce4b3ad6f345614d0edfd66664017f7bc0521f3) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [849f0ee7907e…](https://stellar.expert/explorer/testnet/tx/849f0ee7907e8c5432d7591de761e3c8c555fda049c3487d02ebf56e4452638c) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [1ef6f840a551…](https://stellar.expert/explorer/testnet/tx/1ef6f840a551f45a22e4d0c96aa1e213457ed83f295d99f597d9c6168e58f0a1) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [4365ec5db6f5…](https://stellar.expert/explorer/testnet/tx/4365ec5db6f5b3d4dd37529a7c89042c30a0a4717291797ac3de3aff71e42533) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [2b7c92798e87…](https://stellar.expert/explorer/testnet/tx/2b7c92798e87b122c41bddd7721af72aa46ae78f593c446121d673d01c38de4d) | 50000000 |
| reUSD transfer 1 to next | ✅ | [2e3f6f66e927…](https://stellar.expert/explorer/testnet/tx/2e3f6f66e92761dc70b980cfff0800c6c03d40cca89de398c0dc3abd6a3ee4d9) |  |
| vault transfer 1 to next | ✅ | [c8542262d650…](https://stellar.expert/explorer/testnet/tx/c8542262d650df0b82abbebac62159f23f4038b9e8ba0d0ec9750c98a998e92c) |  |
| margin open 20 XLM 2x | ✅ | [69d0efb76634…](https://stellar.expert/explorer/testnet/tx/69d0efb766341ee5b0ce58933d4be190465b4f82a1dfb350770471f16eb74852) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [d8eadc24faea…](https://stellar.expert/explorer/testnet/tx/d8eadc24faea354e6bb9fc30dfc6ece907f2f43790796171eaaeb10ce38c1267) |  |
| allocator set_mode Edge | ✅ | [72d9b5887287…](https://stellar.expert/explorer/testnet/tx/72d9b5887287d69762f36b21da4243f75dc0cc6493abb34ef74114e27a3de8fd) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-4 — `GCIY6I7GQKXVGUVK7C6MSUTC6TQ6RRL3BGMQD3UKKHWZE423G2GF6T7Z` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [06ddf5f4f131…](https://stellar.expert/explorer/testnet/tx/06ddf5f4f13195308fdbbf3ad2e28e92de384a846a87008219523ea13791cb4e) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [733cbf2457e2…](https://stellar.expert/explorer/testnet/tx/733cbf2457e2312490085f1c1529fe754d10fce7dcfcb6978a5ccb86b8cf716e) | 977993393 |
| vault Edge balance | ✅ | — (view) | 977993393 |
| vault Moderate deposit 50 | ✅ | [027727fff823…](https://stellar.expert/explorer/testnet/tx/027727fff823cf537a45687e741a4b494ef745ab046bff6bb9b389a20d178e85) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [3a27d0c5e449…](https://stellar.expert/explorer/testnet/tx/3a27d0c5e44983bad01109b2b54b27cabcb6264f920f63ac1176d6a2c639f4cc) | 102250179 |
| reUSD mint 100 | ✅ | [b144e90e5ce7…](https://stellar.expert/explorer/testnet/tx/b144e90e5ce7768016be3ebef5476d587d0dc5fcfb2f62ccab1776c1c797fbdf) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [1a2b4cd1bfcf…](https://stellar.expert/explorer/testnet/tx/1a2b4cd1bfcfe5d5298bb1d070092fd66661037201593ea735b26a850d58f8cb) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [d03928b5dc43…](https://stellar.expert/explorer/testnet/tx/d03928b5dc430f5137673c33bb13434c027e21344602cb9187cc838c4180d5ad) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [0569e2aee193…](https://stellar.expert/explorer/testnet/tx/0569e2aee193b7513460373f0ef7b5af708bd6b81c394b7694db28dc0cf8307c) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [d0d9640d9609…](https://stellar.expert/explorer/testnet/tx/d0d9640d9609b50b6102e72ea915d4e1c70cbf2ffc01f5d32367cbc19cc35548) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [145ca899253a…](https://stellar.expert/explorer/testnet/tx/145ca899253a8ed7f3f680662174f40b02c2265c6f874fbe9bd4f458002b323e) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [f22ec07d8af0…](https://stellar.expert/explorer/testnet/tx/f22ec07d8af082ce81373fc72230f6b830bace73327f156685e1647c6ecb58af) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [0840e2123849…](https://stellar.expert/explorer/testnet/tx/0840e2123849685d09061969b8b486bcbba99967f4deb736492febd4fb2c74a1) | 50000000 |
| reUSD transfer 1 to next | ✅ | [152d95f6a438…](https://stellar.expert/explorer/testnet/tx/152d95f6a438df5dffb6309b3f8fb7c1949b80510e67b2769fc945296f014e4b) |  |
| vault transfer 1 to next | ✅ | [1ebcb6377c9e…](https://stellar.expert/explorer/testnet/tx/1ebcb6377c9ee2dee55962fd5ce649fe624a7d01fd492d4722c91ebd52d95128) |  |
| margin open 20 XLM 2x | ✅ | [dac2665ce5f6…](https://stellar.expert/explorer/testnet/tx/dac2665ce5f6200eaf5f74909ddfdff39a6aeac9f8041fbb3d64a4ee6af859f3) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [d2e757a7a9cf…](https://stellar.expert/explorer/testnet/tx/d2e757a7a9cf9abe5d3e21e542aac7860db0ab9a063136d8418088f178f3bf97) |  |
| allocator set_mode Edge | ✅ | [eae3f53434e6…](https://stellar.expert/explorer/testnet/tx/eae3f53434e68af9343bdf76d0911ef6bb0a256b65428afbb61bc8bfacbc7d57) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-5 — `GDWOVJXPBVJMDYLNJ3TIFV6TJWT4WWVIU4MBNDZE5NZ7EXEXC7P466EA` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [c1014a42fda4…](https://stellar.expert/explorer/testnet/tx/c1014a42fda4954a344b546907bd7ea67f3402e3675574f9b2bda80bc6e6ea8b) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [6db03ac1343b…](https://stellar.expert/explorer/testnet/tx/6db03ac1343bad9164db19b5a4380f4f9b4aff3bed0c678954019df7a999b603) | 977993393 |
| vault Edge balance | ✅ | — (view) | 977993393 |
| vault Moderate deposit 50 | ✅ | [4e6be0b93b78…](https://stellar.expert/explorer/testnet/tx/4e6be0b93b7838a6e16f4b7c92352c99d634f7ca7c81ab4435c3320d72008a01) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [79a934a7be71…](https://stellar.expert/explorer/testnet/tx/79a934a7be719046386b88128577da2f925c286b2b814f6b5e49567e03f838b2) | 102250179 |
| reUSD mint 100 | ✅ | [63047e1348b1…](https://stellar.expert/explorer/testnet/tx/63047e1348b12ffdfa046919adb40f8f304eebee032b642d3498d9c9aba4038c) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [eab54c3ee8be…](https://stellar.expert/explorer/testnet/tx/eab54c3ee8be7ff2a3cd765de27a3d9d7a49b3af83757ceaf6c8eab9ad1c4383) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [a0a9a05f61c2…](https://stellar.expert/explorer/testnet/tx/a0a9a05f61c234ac317c51139f07b3f91bc36321677cab286b5aa0ca977048d9) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [048135e67361…](https://stellar.expert/explorer/testnet/tx/048135e6736181e6b7ffa037eb90bd799b9b49578bd879989b8dbaeb29ec6140) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [28be701dd36c…](https://stellar.expert/explorer/testnet/tx/28be701dd36cfbfaf6b9b5d3863a0b4518fb105e746a8163b07504d6f5232da4) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [e1a880322684…](https://stellar.expert/explorer/testnet/tx/e1a880322684d5d1ea2b65b35f9c170e0678cccad538d3c895251ae8a441b011) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [c06a665059d8…](https://stellar.expert/explorer/testnet/tx/c06a665059d8399115d2a65193c5058832d511d3759fff81c14c4b66f66aa13d) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [7a3f96113a2b…](https://stellar.expert/explorer/testnet/tx/7a3f96113a2be9313d2b04bc0cac4d57ffec0bad8fd435db7d7967f77631a1fa) | 50000000 |
| reUSD transfer 1 to next | ✅ | [272532b70cd7…](https://stellar.expert/explorer/testnet/tx/272532b70cd7a50427cc64333b5e0b688603f4bff30f41d40adfb7b8ef59ff8c) |  |
| vault transfer 1 to next | ✅ | [d28883d3b898…](https://stellar.expert/explorer/testnet/tx/d28883d3b8982ca9a0feb3dc7d9f6f2349e95efd0d7ecea2da504fdf0cc1dd32) |  |
| margin open 20 XLM 2x | ✅ | [b631ce7bed79…](https://stellar.expert/explorer/testnet/tx/b631ce7bed7949e2b295d7581129968543ab1bad8da0758283a787607a48b08e) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [f536b209d719…](https://stellar.expert/explorer/testnet/tx/f536b209d719be471ca3384a54484d8c153fc34cc13cac93e03d6780553f2fd9) |  |
| allocator set_mode Edge | ✅ | [a81c5f70cb2e…](https://stellar.expert/explorer/testnet/tx/a81c5f70cb2e0e260678e70aa6608d5c043372157f5c1044dc41f6b81d4f6461) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-6 — `GDH4DYQT2XVLL4RMUBF7VKA2LDVAHU46J3EUVTKAVP6ODK6I633CXOFH` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [4814c64c7eda…](https://stellar.expert/explorer/testnet/tx/4814c64c7edace4a609a196fee91a8a30af87c56bc51a0a7b4c1ea362c1966ac) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [605e1996d0d7…](https://stellar.expert/explorer/testnet/tx/605e1996d0d7403dc406a65d9001a8c1f47ee3608c0705338b5c46d3e714e637) | 977993392 |
| vault Edge balance | ✅ | — (view) | 987993392 |
| vault Moderate deposit 50 | ✅ | [ae73ab5097ec…](https://stellar.expert/explorer/testnet/tx/ae73ab5097ecbd5a7fca6388bf101408704275a9908f09f802b8df2bda072b53) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [286ba2b8e553…](https://stellar.expert/explorer/testnet/tx/286ba2b8e5534c4a54cc9a27dee6e2c2f24bf425efe61083966ce6f96628a695) | 102250179 |
| reUSD mint 100 | ✅ | [4d5bd13f8c8e…](https://stellar.expert/explorer/testnet/tx/4d5bd13f8c8ee3e16c62bf62039dd659e2480e5ac012cfa47e6edc4e8e670c9a) | 1000000000 |
| reUSD balance | ✅ | — (view) | 1010000000 |
| reUSD redeem 10 | ✅ | [ff1cd38eb223…](https://stellar.expert/explorer/testnet/tx/ff1cd38eb22377f07542defd6e7fe37863361132694e00ed759ca199579a1f63) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [0b6e0541eaeb…](https://stellar.expert/explorer/testnet/tx/0b6e0541eaeb37e15ed2c04d22a899f21aac4064020078828b5f868e9c77c8a8) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [116ac23154e1…](https://stellar.expert/explorer/testnet/tx/116ac23154e172dc8390ffca23841ea22677055923f1c3d85887cf898b2aae4c) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [aef728fb2363…](https://stellar.expert/explorer/testnet/tx/aef728fb2363f170707c55c05544ba0f27461c8a30b103589e04359348610614) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [1127bef08e30…](https://stellar.expert/explorer/testnet/tx/1127bef08e3040654f6537ee80650485e2a1f76e271fda0d0491b39bee46b5f5) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [682503e42818…](https://stellar.expert/explorer/testnet/tx/682503e428183173713a6ae2544b96bfa4029679fbe94ac8434967a20c2cd347) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [2ddc26b26b3e…](https://stellar.expert/explorer/testnet/tx/2ddc26b26b3ef932a7c08742368fdc33c5e7495afd6b001ac280da67b9bf3e54) | 50000000 |
| reUSD transfer 1 to next | ✅ | [febaee4ba18f…](https://stellar.expert/explorer/testnet/tx/febaee4ba18f5aed157884cd5c1706cfb07dab765bbd5d8908525aa05fa65f86) |  |
| vault transfer 1 to next | ✅ | [f1668fd8a415…](https://stellar.expert/explorer/testnet/tx/f1668fd8a41569173f92585de632b27b137b02e4de211aa219d0ed8f3825e912) |  |
| margin open 20 XLM 2x | ✅ | [638b1f5fd39d…](https://stellar.expert/explorer/testnet/tx/638b1f5fd39d4df48f290d5259d6d5ff82ed6ef972ad82dd4f9f5b4f1e46109e) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [e1d84ed76f80…](https://stellar.expert/explorer/testnet/tx/e1d84ed76f80a897465313fb62991f70db9140b55b3a4a6c8bf790951477fc31) |  |
| allocator set_mode Edge | ✅ | [f1de8dd4afa3…](https://stellar.expert/explorer/testnet/tx/f1de8dd4afa3065e0d5205a85d40af6d5eb71f82a94d4fc93cd04ede4911e239) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-7 — `GAUZENR3CI6HBGXOH4CNF3HCWXTDIRMNPMZCKIQLT7QYBKZKTTC3UXWX` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [c18a50fc5aa4…](https://stellar.expert/explorer/testnet/tx/c18a50fc5aa44dc091fc9cf1c185c84a7aa87d2a4311608496e010b1c2b4b0b6) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [f06f79dd4279…](https://stellar.expert/explorer/testnet/tx/f06f79dd4279651610b91245f49c8f330f6611a58cf85755495a8c9ac0b80849) | 977993392 |
| vault Edge balance | ✅ | — (view) | 977993392 |
| vault Moderate deposit 50 | ✅ | [ebcb6864afaa…](https://stellar.expert/explorer/testnet/tx/ebcb6864afaa0e8f35e837dad44d196abcfa401f243df783aa854b33aaba257b) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [27673cbd647a…](https://stellar.expert/explorer/testnet/tx/27673cbd647a00cec9f455a2f96e811b01baa01048dde698fb54cc586010e6dd) | 102250179 |
| reUSD mint 100 | ✅ | [1872d9aecf47…](https://stellar.expert/explorer/testnet/tx/1872d9aecf4746bea3817312229961680171dec46e33bdfbc5a133deec5a13b0) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [61dbe4627b0b…](https://stellar.expert/explorer/testnet/tx/61dbe4627b0bcfaab092418324671daf873c8c40278dca662ab7d74b44bee992) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [d47156407f1f…](https://stellar.expert/explorer/testnet/tx/d47156407f1f7d4bbb7b91b5dd893abfb545f61363652d37acbc86610b98f499) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [b09b7ff6af55…](https://stellar.expert/explorer/testnet/tx/b09b7ff6af559f6c4954b05f44b5597d05fa0f93fb454df22644f3f30195f106) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [72368bcfa043…](https://stellar.expert/explorer/testnet/tx/72368bcfa04390c5cb6cf576d522bf3d226f667462995e0106390cc1808bba3a) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [ce8ad49f3295…](https://stellar.expert/explorer/testnet/tx/ce8ad49f32957d50afb0b75d91457e82f39a8286f980ff5e8be535706011ac85) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [35b83fc3720a…](https://stellar.expert/explorer/testnet/tx/35b83fc3720a23114a344f112c560ec29dbe822c15280f5f388300f8be9e9c1b) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [5b02652d66c4…](https://stellar.expert/explorer/testnet/tx/5b02652d66c49ba9fed003d25e82452bd47c14c415ba11d7e112f1b243ec3ac8) | 50000000 |
| reUSD transfer 1 to next | ✅ | [6115622f3ee3…](https://stellar.expert/explorer/testnet/tx/6115622f3ee3b394874c964ba8ecd77c0ee01720a04c495f05a6bac5a169d0aa) |  |
| vault transfer 1 to next | ✅ | [e311eea2ee77…](https://stellar.expert/explorer/testnet/tx/e311eea2ee774a20ecf042fc7b2971a5b2211dd9400336c6f2d693c756fdce0f) |  |
| margin open 20 XLM 2x | ✅ | [c5989c1fe49a…](https://stellar.expert/explorer/testnet/tx/c5989c1fe49a80c25deac2fc9c63b6730f2aeef6df40721f42a35c3e4d78060f) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [151dace43552…](https://stellar.expert/explorer/testnet/tx/151dace43552b0f77f747a0ace94e22357e42bbb3aabefbf1bbf452f01b187de) |  |
| allocator set_mode Edge | ✅ | [986652b72f8c…](https://stellar.expert/explorer/testnet/tx/986652b72f8cdf9115c2eda1f43a03630cabc1d9934b501f4f5849cc40cf503d) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-8 — `GAM7QKIW3SYOZJFVPZIGNZMSHIPE5G6ZGCYVHN6B75DAOSJTDZEXR5XT` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [8a1c840a172c…](https://stellar.expert/explorer/testnet/tx/8a1c840a172cf8e8c2228c2c2168434d1a33598b7165f0fb0171522f641bd97e) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [b48241f65ba0…](https://stellar.expert/explorer/testnet/tx/b48241f65ba0475d132b462c511191a5f5b98373243c74bbf286f4ba5a78a30c) | 977993392 |
| vault Edge balance | ✅ | — (view) | 977993392 |
| vault Moderate deposit 50 | ✅ | [5f3ea28c152d…](https://stellar.expert/explorer/testnet/tx/5f3ea28c152d0f6790d78e7464a0686f2250b5b407201db01f74139d294c1bc9) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [294eebac907c…](https://stellar.expert/explorer/testnet/tx/294eebac907c0c195281280f0ddfebd4b6cf8ac94ab5cb3f2843edfd77795477) | 102250179 |
| reUSD mint 100 | ✅ | [14862da476bc…](https://stellar.expert/explorer/testnet/tx/14862da476bcd811bb809417ef522f87a0c495701df1ffd929d92a52f1e555a2) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [3f79763d6159…](https://stellar.expert/explorer/testnet/tx/3f79763d615959790bb36b4820ac9c08e822873a7d2c4decef7eb7e571f8b82b) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [f9d91181def0…](https://stellar.expert/explorer/testnet/tx/f9d91181def08a5a5b9b9abed25f98dd4c3a678e8df9f7d02895e8c53fea2c73) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [7779f7773d54…](https://stellar.expert/explorer/testnet/tx/7779f7773d545c40a072fe25cb286362f899073cde1b5516baaa76c2ed3306da) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [0558b11d7d2b…](https://stellar.expert/explorer/testnet/tx/0558b11d7d2b3daae20e1b1240f53d7283855f6c720271411ffbad56e4cd7bd7) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [9d43f1eb1da3…](https://stellar.expert/explorer/testnet/tx/9d43f1eb1da3a752e43191aeabd72b013b0c6ed7223d97f92dc457e69f0e972a) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [7890609837b6…](https://stellar.expert/explorer/testnet/tx/7890609837b64126e4a43c0b1cf61aad442fd735ae92f7ced13b0d055830ee38) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [adfdd0306b88…](https://stellar.expert/explorer/testnet/tx/adfdd0306b88086c0caf174e22db782834d89c07433bacabb35e5160a3343666) | 50000000 |
| reUSD transfer 1 to next | ✅ | [45a41f03ef4c…](https://stellar.expert/explorer/testnet/tx/45a41f03ef4ccc8338969bc1d2461472b5dc1455564dd6d37b486f2228f7c199) |  |
| vault transfer 1 to next | ✅ | [fdf31058951c…](https://stellar.expert/explorer/testnet/tx/fdf31058951c1394070077dc4443923af8729efb97a205277dde81fb8f8664bf) |  |
| margin open 20 XLM 2x | ✅ | [564c1605e4e8…](https://stellar.expert/explorer/testnet/tx/564c1605e4e8413cbf63650779588291496249e4606fc369b1bedd85e9246612) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [ba787b1cdd8e…](https://stellar.expert/explorer/testnet/tx/ba787b1cdd8ed1a40c833165ba368f9f036ce2b612d781ef20a09a9ad21faee8) |  |
| allocator set_mode Edge | ✅ | [f3bdec18411b…](https://stellar.expert/explorer/testnet/tx/f3bdec18411b331c8701692012dba47d86f8bbc6ab0dde42a3f5fbefe3e82455) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-9 — `GAU7S75KMTLUJRLDUHKOMQSG5UAU65P64FLPXITXFGYA7MUXBCTHWO7A` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [c71a95757eda…](https://stellar.expert/explorer/testnet/tx/c71a95757eda651101e4c19a1d62e16b5acd71fd275e0ec8a6a76deae33fee60) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [b99a6c7d2831…](https://stellar.expert/explorer/testnet/tx/b99a6c7d2831a284c8028ae2261943a11ab774824004438f2b318ccb770406bf) | 977993392 |
| vault Edge balance | ✅ | — (view) | 977993392 |
| vault Moderate deposit 50 | ✅ | [7a1340433596…](https://stellar.expert/explorer/testnet/tx/7a13404335967926ed39363812cd018fbd64765283a13ff5177f0d745c58da74) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [90b39023ebb5…](https://stellar.expert/explorer/testnet/tx/90b39023ebb5a50daba923d05d8542f2edbc467b9485185886c1e945d73561ea) | 102250179 |
| reUSD mint 100 | ✅ | [be72f9b40d5b…](https://stellar.expert/explorer/testnet/tx/be72f9b40d5b28e799e5a906c4d7a677ebd445b535d58600495e66c77144b7c6) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [56633794f35c…](https://stellar.expert/explorer/testnet/tx/56633794f35c0119288acfe3fd2336338e84298491df32bb90e4156816da0e6c) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [112d1d6ecbc6…](https://stellar.expert/explorer/testnet/tx/112d1d6ecbc68dc657c029d3c101fd3516b0952acb3f88b2f3c93fae75ec4fc1) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [2b482f8c993d…](https://stellar.expert/explorer/testnet/tx/2b482f8c993dca19e358592bf8b9b0129856af618903b2871d9420737a76aa8d) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [2e3098587fdd…](https://stellar.expert/explorer/testnet/tx/2e3098587fdd0170beff26f27b68fdeb70b5bac74de20d56bd73a0d1868f67b4) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [ff1e150fb620…](https://stellar.expert/explorer/testnet/tx/ff1e150fb6200d06bee38de67c286cdf9e591a28fa2c2b30b2a0e7b6d1bcfc49) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [9374e6564f54…](https://stellar.expert/explorer/testnet/tx/9374e6564f540ae82f8545bfbc1241c6ca9dfa9103af7317707fe5e3b36dadc0) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [c004ef74c6cd…](https://stellar.expert/explorer/testnet/tx/c004ef74c6cd197007d8c0db1803a87bbb676eee403b373a3c9ccd80c3cceb26) | 50000000 |
| reUSD transfer 1 to next | ✅ | [2cd050d8bee0…](https://stellar.expert/explorer/testnet/tx/2cd050d8bee0f729ad52b1e7eac5f9a1af4acae11c0296b4e77e5c61589f2fc7) |  |
| vault transfer 1 to next | ✅ | [4436cf2a455b…](https://stellar.expert/explorer/testnet/tx/4436cf2a455bbe1036df8f6e620416ebc21cc2157d8259bf04ccdf5e2abbeb02) |  |
| margin open 20 XLM 2x | ✅ | [7c4825666334…](https://stellar.expert/explorer/testnet/tx/7c4825666334cb5ae8ac628ea838becd6395db8f7d3363bbb6b469eb6eba46e6) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [3f969ed1a696…](https://stellar.expert/explorer/testnet/tx/3f969ed1a696f929d3702619589405988280cda3f783ea54029a8088abca68d8) |  |
| allocator set_mode Edge | ✅ | [f43485542c6f…](https://stellar.expert/explorer/testnet/tx/f43485542c6f8ba0165ade66b7d18d1ba08ddc1ff44796d0b793c12092c0d105) |  |
| allocator mode | ✅ | — (view) |  |

## repay-stress-10 — `GCY6T7U2DE4OR6V3LF5XIBK6JLC5Q6U5IMBJ3WVMFU4KYKTKNFMJCKR5` (24/24 lolos)

| Langkah | Hasil | Tx | Return |
|---|---|---|---|
| faucet_mint 1000 | ✅ | [67a8fef0e4c3…](https://stellar.expert/explorer/testnet/tx/67a8fef0e4c3ded0e31480a4080ba27d68f3a852f92af17e0e5d51bf5e79c19b) |  |
| faucet balance | ✅ | — (view) | 10000000000 |
| vault Edge deposit 100 | ✅ | [18f9354dbfde…](https://stellar.expert/explorer/testnet/tx/18f9354dbfdefd3abc1c36974f3dfbad3906be609acf7d636937afa8ea38b69b) | 977993392 |
| vault Edge balance | ✅ | — (view) | 977993392 |
| vault Moderate deposit 50 | ✅ | [5d4c9a379d87…](https://stellar.expert/explorer/testnet/tx/5d4c9a379d878243f832e30cfe28942e8083b10ad57470d1518251ad0afb8715) | 500000000 |
| vault Edge withdraw 10 shares | ✅ | [7b2b45ddad46…](https://stellar.expert/explorer/testnet/tx/7b2b45ddad460b72011123f38499321e3c4f40998a01b89afcf033db1c1c8d7d) | 102250179 |
| reUSD mint 100 | ✅ | [abaee68f18e7…](https://stellar.expert/explorer/testnet/tx/abaee68f18e79d72454c6bf48d9ac5a97d33072dad4729808b455556d26d6329) | 1000000000 |
| reUSD balance | ✅ | — (view) | 999999999 |
| reUSD redeem 10 | ✅ | [364270fac820…](https://stellar.expert/explorer/testnet/tx/364270fac8207db74c80a5a50ad1236bdb63047b4c842fde057a571563079089) | 99900000 |
| xv3 deposit_funding 20 | ✅ | [87b0a8075fa0…](https://stellar.expert/explorer/testnet/tx/87b0a8075fa06d3b08d2fe09f54a44e456aca3aee4f8b595fa9ff4eb7d19ac2c) | 199999180 |
| xv3 deposit_leveraged 10 | ✅ | [3997f3fd236e…](https://stellar.expert/explorer/testnet/tx/3997f3fd236ea91c993b712de5481145a771c1b32df05c0ce14f429eebead1ff) | 100001100 |
| xv3 lev_balance | ✅ | — (view) | 100001100 |
| xv3 redeem_leveraged 5 | ✅ | [04992470fbdc…](https://stellar.expert/explorer/testnet/tx/04992470fbdc2c5d81411bbece36cc69a947582096018e7a4181fd5be570c62c) | 49999450 |
| xv3 redeem_funding 5 | ✅ | [57ffe35338f4…](https://stellar.expert/explorer/testnet/tx/57ffe35338f406bc7b253028397e92276d71f4c62616b6349aecb30555d58fc0) | 50000205 |
| xv2 deposit_leveraged 10 | ✅ | [32fdd3165de8…](https://stellar.expert/explorer/testnet/tx/32fdd3165de885865eeac6e58690835dfd95a03e40c3a888a5c1f2494050aeff) | 100000000 |
| xv2 redeem_leveraged 5 | ✅ | [a3644938c465…](https://stellar.expert/explorer/testnet/tx/a3644938c46572727b1f2158d6154ca542666be2db7f1ad7eacc7989bb23adfb) | 50000000 |
| reUSD transfer 1 to next | ✅ | [4c99889d52c7…](https://stellar.expert/explorer/testnet/tx/4c99889d52c77843562ab1f8a18c57a49693007107df4587ce1d95bc1ec40b49) |  |
| vault transfer 1 to next | ✅ | [83f2c96faf99…](https://stellar.expert/explorer/testnet/tx/83f2c96faf99a64a80600c231a5b41155b2316329197289fe6a025e46af7fc8c) |  |
| margin open 20 XLM 2x | ✅ | [072f2f09cb3c…](https://stellar.expert/explorer/testnet/tx/072f2f09cb3ccf30e5b881d43413a573a9d9ae65a1667e7c29a62fc97a019faa) | 24278000 |
| margin position | ✅ | — (view) |  |
| margin health_factor | ✅ | — (view) | 18000000 |
| margin set_self_repay on | ✅ | [56c981c9b345…](https://stellar.expert/explorer/testnet/tx/56c981c9b345d45c489f4fbce1ed47073151fe8863aa0636afe6b3bdec04db7e) |  |
| allocator set_mode Edge | ✅ | [a5414b3e837d…](https://stellar.expert/explorer/testnet/tx/a5414b3e837d61cb0f6184618e599a0fae4c325ad05bd78cb5cc8a12669a86eb) |  |
| allocator mode | ✅ | — (view) |  |

Raw log: `stress-10wallet-raw.log`, data: `stress-10wallet.json`, script: `stress-10wallet.py` (folder yang sama).
