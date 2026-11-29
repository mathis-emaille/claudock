# Building

Requirements (Windows): Rust with the MSVC toolchain, Node 20+ and the Visual Studio C++ build
tools.

```powershell
npm install
npm run dev       # run in development, with live reload of the interface
npm run build     # NSIS installer in src-tauri/target/release/bundle/nsis
```

The interface in `src/` is plain HTML, CSS and JavaScript: there is no bundler and no build step,
edit and reload.

## Checks

The CI runs these on every push and pull request; run them before opening one:

```powershell
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Testing notifications

Right click the bell in the top bar (or Settings > Notifications > Test) to send a sample
"finished" notification, then a sample question a few seconds later.
