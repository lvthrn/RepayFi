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
Edge vault CBFEZ2V6BLOHPJLVD7DBIYP7C5OMMCGLDRJOIE3LE277ERXNSKWBDWK7
Moderate vault CCUWZDV6R3D37VPR7Y4QT6N6CFQKMZMC24GQNULFS4HFA5Q2UFXJ7BVA
rwaEUR vault CDZYJCGXQTZZ7STW6XNHJPC5TWD5P6EB3EXUJNC24Z4IFOV4VZO72ISR
Basket vault CBOHUXDIXZQUAJUKZJ2FFI25RBIWVTKUN2L6ECOAZZI5WNWMMRNY2Z5V
Stable Delta vault CANAMTM36O5ODVFN4TLWVCEL7W4563A7GOFV5MIPTCEFY7XSXU7GBASY
margin CDHZCKYICVS5EUMTQASJBX63LBMXKXXV6QTXOZLBJ3CFYGA3M33FCBDT
mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4
wrapped_rwa CBN572U2YQD5FC5T47Y5WUGLFRT2Y3S4LILALWNY3TNJHRU2CD5OVKK4
allocator CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD
## Disclosure
Mock RWA and mock Spectra PT on testnet. Points are leaderboard tracking only, excluded from APR, no token promise.
