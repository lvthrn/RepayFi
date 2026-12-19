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
Edge vault CAP3ZPTVPGMWL2VR5JCE6NGBOU7AI6XBPRXKMPD4EFM7HT6ZJUUB7WAQ
Moderate vault CBEXGZLUY6GIPX6MOOUQBJNWNPX7FIGWSYI5OLRJIG5XBXNYUS443CCF
rwaEUR vault CCCZCSY76T77OTAIFWCNNKMIJHE4PP3MUWELSJKYDRF6V6ZH3JR43EFK
Basket vault CCTMJFB7AXPDHUVB3QOL76KUIMMDBCPURXFI6EK5XZ4KA4CF7SXVQGNW
margin CC2BSUFHKHZO7FHRRD6F5PAZDVKIWNIZVBGD26EFYRYTYTZ6HUNXRA72
mock_rwa faucet CAGCCP5A7HM5YMYZEOMCBY4K6C4DMLOFPLJSIL6PW4IPRKSW274KM5R4
wrapped_rwa CCNNKI4LUTKIR3IRWDST6UHSX25I4O5PEIGXLNF76O5C3ASLTQ6U6YDW
allocator CAXRBSGCONWXP6TGRAQRMF3VRR324CWRCOH3YRODV2XLOTR5MCP6BS6F
## Disclosure
Mock RWA and mock Spectra PT on testnet. Points are leaderboard tracking only, excluded from APR, no token promise.
