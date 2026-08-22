# Project Notes

## Contract: NFT Marketplace (escrow-based)
- Crate name is `hello-world` → release WASM is at `contract/target/wasm32v1-none/release/hello_world.wasm` (NOT `contract.wasm`)
- 18/18 tests pass (`cargo test` in `~/project/contract`)
- Payment token: XLM via SAC passed to `init(token)`. Internal escrow ledger (`Balances` map) — users must `deposit` before buy/bid/offer; sellers receive internal balances they can `withdraw`.
- Royalties enforced on every sale path (buy / settle_auction / accept_offer), max 1000 bps.
- NFT escrow: owner set to contract address while listed/auctioned; direct `transfer` blocked in that state.
- Client integration status: NOT started — awaiting deployed contract address (C...) from user to generate TS bindings.
