# Schess

[Play Schess in your browser](https://shimijp.github.io/schess-web/) · [Engine source](https://github.com/Shimijp/shimon-chess)

Schess runs locally in your browser. The board, controls, and move history use Rust and egui. A Web Worker runs the engine's negamax search in WebAssembly. No chess server, account, or API key is needed.

## Play

Select a piece and a destination, or drag the piece. Choose White or Black and press **New game** to start over. Search depth ranges from 1 to 5 plies and applies to the next search. Higher depths can take longer, especially on phones. **Undo** returns to your last decision, including during a search. **Flip** rotates the board without changing your side.

Games last until the page reloads or you start over. The app automatically draws on stalemate, threefold repetition, the 50-move rule, and common insufficient material positions.

## Build locally

Use stable Rust, Python 3, and the wasm-bindgen CLI version pinned below. Run these commands in the project root.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
cargo test --locked
cargo build --release --target wasm32-unknown-unknown --locked
wasm-bindgen --target web --no-typescript --out-dir dist target/wasm32-unknown-unknown/release/schess_web.wasm
cp web/* dist/
cp assets/OFL.txt dist/
python -m http.server 8080 --bind 127.0.0.1 --directory dist
```

Open [localhost:8080](http://localhost:8080/). Use a browser with WebGL and WebAssembly.

## Update the engine

The `schess` dependency in `Cargo.toml` points to a specific Git revision of [Shimijp/shimon-chess](https://github.com/Shimijp/shimon-chess). To deploy a newer engine, change `rev` to the new commit hash, run `cargo test` to refresh the lockfile, and commit both files. The search adapter in `src/lib.rs` mirrors the engine's UCI root evaluation. Check it if the engine API changes.

Pushes to `main` run tests, build the static files, and deploy to GitHub Pages through [GitHub Actions](https://github.com/Shimijp/schess-web/actions).

## Artwork

The piece and icon drawings are compiled by `build.rs`. Lato is bundled under the [SIL Open Font License](assets/OFL.txt).
