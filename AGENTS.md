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
Edge vault CAQKZL23PZI5JC7WP5PPQPKZ2W3IVA2TAAFKZMVYQ25YEL3ZBCLOKUYQ
Moderate vault CAV62QNDQSSCRGIDJJNF23WGVIIGPHC5GR6G2UNRTUHP7LT36KZBEHU7
rwaEUR vault CDFKEKNVBMLCAZH7Q7XBTVOD6ZIUP3RTZGUUZMXSBHSKPMBZKO7QCQVT
Basket vault CCXXOY5YU62HTDPDOYGQGVGXNOTF5YP6P4VARBZGRXOQ2FWH4A3H5IRS
Stable Delta vault CAH6FEDCY3WAJPCFEVTE46BNXXKMQZFOUEKUF6OLHTMDHYZTOAI5K5L2
margin CDC6WDDEQOZTPDJBHVWDL2MRRLAHG45OEF6UDQ7NKXKDFFQRGQCYIN25
mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4
wrapped_rwa CB66LEZVZUDZCLPTOO2MLCH4NHNPJGCI2XGYNSEQYUDT4KQIAKJP64AA
allocator CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD
## Disclosure
Mock RWA and mock Spectra PT on testnet. Points are leaderboard tracking only, excluded from APR, no token promise.
