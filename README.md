# DevTask
Offline-first, single-user personal productivity for Windows, macOS, Android and iOS/iPadOS.

## Status
Goal 1 foundation, reconstructed from the project handoff. Original Git history was not available. The current screen is a runtime diagnostic, not the final design. Google Stitch is required for Goal 2 and no generated UI has been integrated yet.

## Run
Install Node.js, Rust and the platform prerequisites from https://v2.tauri.app/start/prerequisites/.
```sh
npm install
npm run test
npm run build
npm run tauri dev
```
For Android, set up Android Studio, SDK/NDK and Rust Android targets, then run `npm run tauri android init` and `npm run tauri android dev`. For iOS, use macOS with Xcode and Rust iOS targets, then `npm run tauri ios init` and `npm run tauri ios dev`. See https://v2.tauri.app/develop/. Use native build hosts for installers/signing; no installed binary is provided yet.

Run independent schema checks: `python -m unittest discover -s tests -v`. Native Rust tests: `cargo test --manifest-path src-tauri/Cargo.toml`.

## Documentation
- [Requirements](docs/product-requirements.md)
- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Local data and privacy](docs/data-and-privacy.md)
