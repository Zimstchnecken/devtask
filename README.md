# DevTask

Offline-first, single-user personal productivity application for Windows, macOS, Android and iOS/iPadOS. It uses Tauri 2, React and SQLite. No web server, account, hosted database, or internet connection is required for day-to-day use.

## Core modules

Today, Tasks, Projects, Goals and milestones, Calendar, Focus, Notes, and Settings with local backup/restore. The responsive interface follows the [Google Stitch design project](https://stitch.google.com/projects/1011954111611976827). The Stitch design is a reference; this repository contains the actual native application implementation.

## Test builds and installation

The [GitHub Actions page](https://github.com/Zimstchnecken/devtask/actions) lists platform build runs. Open a successful **Release candidate packages** run and find Windows x64 EXE/MSI and macOS universal DMG artifacts. Open a successful **Mobile foundation** run for an Android ARM64 debug APK. Artifacts are retained temporarily and may require a GitHub sign-in.

These are development/test packages, not signed production releases. Windows packages are unsigned and macOS uses ad-hoc signing rather than Developer ID notarization. Android uses debug signing. iOS simulator compilation does not produce an installable iPhone IPA; device distribution requires Apple signing and provisioning. Do not disable operating-system security checks. See [release checklist](docs/release-checklist.md) for verification and remaining steps.

## Run from source

Install Node.js, Rust and platform prerequisites from https://v2.tauri.app/start/prerequisites/.
```sh
npm ci
npm run test
npm run build
npm run tauri dev
```
Android: set up Android Studio, SDK/NDK and Rust Android targets; run `npm run tauri android init` and `npm run tauri android dev`. iOS: use macOS, Xcode and Rust iOS targets; run `npm run tauri ios init` and `npm run tauri ios dev`. See https://v2.tauri.app/develop/.

Independent SQLite tests: `python -m unittest discover -s tests -v`. Native tests: `cargo test --manifest-path src-tauri/Cargo.toml`.

## Documentation
- [Requirements](docs/product-requirements.md)
- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Local data and privacy](docs/data-and-privacy.md)
- [Release checklist](docs/release-checklist.md)
