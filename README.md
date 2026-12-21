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

## Desktop sticky tasks (Windows and macOS)

Pin any unfinished task from a task list using its pin icon. Each task has its own independently draggable, resizable, always-on-top window, with a deadline, priority, notes, completion and 15-minute snooze. Multiple notes can stay open simultaneously. Completing a note updates the original task. Pinned notes reopen when DevTask starts; their exact previous window coordinates are not yet persisted. The native close button closes a note for this session; use Unpin to remove it permanently, or Settings to reopen a pinned note.

By default, high-priority tasks due tomorrow, today, or overdue open an automatic reminder (once per due date, unless snoozed). In Settings you can disable automatic deadline reminders and opt into launching at OS sign-in. Closing the main window minimizes it to the tray when available; Quit in the tray exits the app and stops reminders until relaunched. The desktop companion is offline and needs DevTask to be running. Mobile builds keep the usual task UI; native Android/iOS home-screen widgets are not part of this desktop phase.
