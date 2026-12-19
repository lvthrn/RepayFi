# RepayFi — How to run
Deposit T-bills. Debt pays itself.
## Build and test
export PATH="$HOME/.cargo/bin:$HOME/workspace/tools:$PATH"
cargo test
stellar contract build
## Frontend demo
Open frontend/index.html in a browser. Simulation only, no wallet signing.
## Testnet contracts (19 Dec 2026)
vault CD6EMY7JSOVMBLOLKIFDADJ5SRKV6HKZQNAH5MJLLLJNWHCVJFDGFJH7
margin CC2BSUFHKHZO7FHRRD6F5PAZDVKIWNIZVBGD26EFYRYTYTZ6HUNXRA72
mock_rwa CA63ONRMRRXSTJTNGCYPSENG2U4QWJULTP7ICEQJMY3ZC6ZMYIZQQYEY
wrapped_rwa CAY3UZF4QF4UJSEHFAIJWSNO7ATXQDXDRETBVQOP3YUKLTLGOB2RKWJT
allocator CAXRBSGCONWXP6TGRAQRMF3VRR324CWRCOH3YRODV2XLOTR5MCP6BS6F
## Disclosure
Mock RWA and mock Spectra PT on testnet. Points are leaderboard tracking only, excluded from APR, no token promise.
