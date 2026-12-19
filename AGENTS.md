# RepayFi — How to run
Deposit T-bills. Debt pays itself.
## Build and test
export PATH="$HOME/.cargo/bin:$HOME/workspace/tools:$PATH"
cargo test
stellar contract build
## Frontend demo
Open frontend/index.html in a browser. Freighter wallet on Stellar Testnet:
connect, mint mock mTBILL from the faucet, deposit into a vault (real testnet tx).
## Testnet contracts (19 Dec 2026)
Edge vault CAJPOYZDHNRV4UAYNGFVEPLVXYDALGEADJHRWG26VPMGKXA23SWNX2RR
Moderate vault CDPDIQ6TRTHSSTUQQMFFLBCPWM5QOUGBTXWGYUNIDCCAXAHVFYL2U24Y
rwaEUR vault CDOK35UFWHKM5OW6QXCSMA7UZLVX2TPAT5KXGGQUJ2J4UYCUT2PSD73A
Basket vault CDTF5IKF3Z6FW4YQX76RJYEZFDGKAJH6DUE5QZ6QDSXSQGBIJONZPB5R
Stable Delta vault CCG5FKNIHOKGGPFXKCQIM3XTN25PXDMXDECQRQZULJBF6YPSE5UIHYWB
margin CCAARE2U4PK4YZGUR5BQ6SUOUEVPE4ALRC7VG4ZQTXJR2ZL574GLVUHD
mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4
wrapped_rwa CCTFEAQ3K7ZGIIA3TVPPQTUQ3WRMFZT4F4NRGSPPHYXZL7ZFQF7BV3F4
allocator CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD
## Disclosure
Mock RWA and mock Spectra PT on testnet. Points are leaderboard tracking only, excluded from APR, no token promise.
