# DevTask

An offline-first personal task and project planner for Windows, macOS, Android and iOS/iPadOS, built with Tauri 2, React and SQLite. No server, account, cloud database or internet connection is required after installation for everyday use.

## Quick start — Windows 11 laptop (recommended)

**You do not need to install Git, Node.js, Rust, VS Code or a database to use the prebuilt Windows app.** Use the installer, not the GitHub source-code ZIP.

1. Open the [verified sticky-task desktop build](https://github.com/Zimstchnecken/devtask/actions/runs/50822540096). Sign in to GitHub with access to this repository if prompted.
2. Scroll to **Artifacts** and download **DevTask-Windows-x64-test-installers**.
3. Extract the downloaded ZIP using Windows File Explorer (**Extract All**).
4. Inside the extracted directory, locate the setup `.exe` or the `.msi` installer and `SHA256SUMS.txt`. Check the installer hash before installing (see below). Choose **one** installer; the EXE is recommended for typical personal use.
5. Run the verified installer normally and follow its prompts. Open **DevTask** from the Start menu. These are unsigned development/test installers; if Windows blocks the installer, do not turn off security protections. Use a trusted locally built copy or wait for a signed release.
6. Once DevTask opens, go to **Tasks → New task**, add a title, select a priority and optional due date, and choose **Save changes**. Data is stored in a local SQLite database automatically.

To check the downloaded installer in PowerShell, open the extracted artifact folder in File Explorer, open a terminal there, then run:

```powershell
Get-ChildItem -File -Include *.exe,*.msi -Path .\* | Get-FileHash -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Compare each hash with the corresponding filename in the checksum file. A match checks download integrity, not publisher identity.

## Set up desktop sticky tasks (Windows and macOS)

1. Go to **Tasks** or **Today** and find an unfinished task.
2. Click its **pin icon**. A separate, always-on-top sticky task window appears.
3. Repeat for other tasks to display multiple independent notes. Drag their native title bars to arrange them on your desktop and resize the windows as needed.
4. **Complete** marks the original task done; **15m** snoozes the window for 15 minutes; **Unpin** removes its persistent pin without deleting the task. Closing with the operating system's title-bar X closes the note for the session; Settings can reopen a pinned note. The in-note X dismisses/unpins it.
5. Go to **Settings → Desktop sticky tasks**.
   - **Automatically show high-priority tasks due tomorrow or earlier**: on by default. An unfinished high-priority task due tomorrow, today or overdue triggers a sticky reminder (once per due date, unless snoozed). Allow about 15 seconds for the background check while DevTask is running.
   - **Start DevTask automatically when I sign in**: enable this if you want reminders after restarting your laptop. This is optional, not enabled automatically.
   - Click a pinned task's name in this section to reopen its window.
6. Close the main window to keep DevTask running in the system tray when available. On Windows, check the hidden-icons arrow if the tray icon is not immediately visible. Click DevTask's tray icon or select **Open DevTask** to return to the dashboard. Select **Quit DevTask** to stop the background process.

Pinned tasks reopen after relaunch, but exact window coordinates are not yet remembered. Reminders only work while DevTask is running; they do not wake a sleeping or powered-off laptop. Desktop sticky windows and launch-at-login are not implemented as native mobile widgets.

### First-run sticky-task test

Create two sample tasks, one **High** priority due today and one due later. Pin both, drag them apart and confirm they remain separately visible. Snooze one and check that it returns after 15 minutes; complete the other from its sticky window and verify it is marked done in the dashboard. Close the dashboard, confirm it remains in the tray and reopen it. After enabling launch-at-login, sign out and back in to test startup and pinned-window recovery.

## Prebuilt packages for other platforms

| Platform | Download or build status |
| --- | --- |
| Windows x64 | [Desktop build](https://github.com/Zimstchnecken/devtask/actions/runs/50822540096) — `DevTask-Windows-x64-test-installers` (EXE/MSI) |
| macOS (Intel and Apple silicon) | [Desktop build](https://github.com/Zimstchnecken/devtask/actions/runs/50822540096) — `DevTask-macOS-universal-test-dmg` (DMG) |
| Android ARM64 | [Mobile build](https://github.com/Zimstchnecken/devtask/actions/runs/50822540086) — `devtask-android-debug` (debug APK) |
| iOS/iPadOS | Simulator build passed; a signed physical-device IPA has not been produced. |

The linked builds compiled the sticky-task update (`df95572`), and their workflows succeeded. They are **test packages**, not signed production releases. GitHub Actions artifacts are temporary; when a link expires, visit [Actions](https://github.com/Zimstchnecken/devtask/actions), select the latest successful **Release candidate packages** or **Mobile foundation** run with the desired features and download the named artifact. A source-code ZIP is not an installer.

On macOS, extract the artifact, verify the DMG checksum using `shasum -a 256`, then open the DMG and follow its installation instructions. The DMG is ad-hoc signed, not Developer ID notarized. On Android, extract the artifact and install the ARM64 debug APK using your device's normal app-installation process, only if your device permits the trusted test package. Do not weaken global security settings. On iOS, use an authorized Mac and Xcode for signing/provisioning and device installation, or distribute via TestFlight/App Store after signing. See the [release checklist](docs/release-checklist.md).

## Developer setup — build from source on Windows

Use this route if you want to modify DevTask in VS Code or build your own installer.

### Prerequisites (install once)

- Git for Windows: https://git-scm.com/download/win
- Node.js 22 (matches CI): https://nodejs.org/
- Rust stable with the Windows MSVC toolchain: https://rustup.rs/
- Visual Studio 2022 Build Tools or Visual Studio with **Desktop development with C++** workload and a Windows SDK.
- Microsoft Edge WebView2 Runtime (normally included on Windows 11).
- Python 3 (optional, for independent SQLite tests).

Refer to the [official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Restart PowerShell after installing tools. Verify prerequisites:

```powershell
git --version
node --version
npm --version
rustup update stable
rustup default stable-msvc
cargo --version
```

### Clone and launch

```powershell
git clone https://github.com/Zimstchnecken/devtask.git
cd devtask
npm ci
npm run tauri dev
```

Use a GitHub-authorized account if the repository is private. If you already cloned it, open the existing project directory instead and update your branch safely. The first build downloads dependencies and may take several minutes. The app initializes its SQLite database itself; there is no PostgreSQL, SQL Server, API key, .env file or separate backend to configure. Use `npm run tauri dev` (not just `npm run dev`) for native storage, sticky windows and the tray.

### Build native Windows installers and run checks

```powershell
npm run test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
python -m unittest discover -s tests -v
npm run tauri build -- --bundles nsis,msi
```

Expected output directories are `src-tauri/target/release/bundle/nsis/` (EXE) and `src-tauri/target/release/bundle/msi/` (MSI). Build with the same project directory open.

If the native window fails to start, check that Rust is using MSVC and the Visual Studio C++ workload and WebView2 are present. If the browser shows Preview mode, launch the native app using the Tauri command above. Back up data using **Settings** before reinstalling or experimenting with database changes.

## Developer setup — macOS, Android and iOS

Follow [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/) first, clone the repository and run `npm ci`.

- **macOS:** install the Xcode command-line tools and Rust, then use `npm run tauri dev` or `npm run tauri build -- --bundles dmg`.
- **Android:** install Android Studio, configure SDK/NDK, Java and Rust Android targets. Run `npm run tauri android init` if the generated Android project does not already exist, then `npm run tauri android dev` with a configured device/emulator. Build an APK with `npm run tauri android build -- --apk`.
- **iOS:** requires macOS, Xcode and Rust iOS targets. Run `npm run tauri ios init` if the generated iOS project does not already exist, then `npm run tauri ios dev`. Device distribution requires valid Apple signing and provisioning; a simulator build is not an installable iPhone IPA.

## Core modules and documentation

Today, Tasks, Projects, Goals and milestones, Calendar, Focus, Notes, and Settings with local backup/restore. The responsive interface follows the [Google Stitch design project](https://stitch.google.com/projects/1011954111611976827). The Stitch design is a reference; this repository contains the native implementation.

- [Requirements](docs/product-requirements.md)
- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Local data and privacy](docs/data-and-privacy.md)
- [Device acceptance and release checklist](docs/release-checklist.md)

The build pipeline passed; physical-device acceptance testing is still outstanding.
