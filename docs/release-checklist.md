# Device acceptance and release checklist

Build success is not proof of end-to-end functionality. Test on a clean install with fictional data only (not real records).

## Windows 11 x64 (primary laptop)
- [ ] Download the EXE or MSI artifact from a successful run and verify SHA-256.
- [ ] Install and launch normally. Retain system security settings. Confirm no server/login requirement.
- [ ] Disconnect network after installation. Create an unscheduled task and a task due today, set priority, edit details, complete/uncomplete and delete.
- [ ] Create project, assign tasks, archive and restore; check task links survive.
- [ ] Create goal and multiple milestones, complete one, verify progress.
- [ ] Add, edit and delete calendar events; switch month/week and check due tasks.
- [ ] Start, pause, resume and complete a focus session; check history and reopen app during an unfinished session.
- [ ] Create/search/edit/save a note, change preferences, then relaunch.
- [ ] Generate backup, change records, restore backup; verify safety copy and original records. Attempt restoration of malformed JSON and invalid relationships; verify existing data remains intact.
- [ ] Pin two unfinished tasks; drag and resize them independently, verify always-on-top and complete/unpin without deleting the original task.
- [ ] Test a high-priority task due today, snooze for 15 minutes, verify automatic reminder and that it does not repeatedly reopen after dismissal.
- [ ] Close main window, verify tray reopen, Quit behavior, and opt-in launch-at-login. Relaunch and verify pinned tasks reappear (exact position restoration is not implemented).
- [ ] Verify keyboard shortcuts, visible focus outlines, tab order, light/dark contrast and 1366x768 window layout.

## macOS
- [ ] Verify universal DMG checksum; test on Intel and Apple silicon.
- [ ] Repeat primary workflow. For normal public distribution, sign with Developer ID and notarize by Apple.

## Android
- [ ] Test ARM64 debug APK on a real Android device with permission to install this known test application; keep security protections active.
- [ ] Test back navigation, soft keyboard, keyboard dismissal, dark mode, rotation and safe-area navigation.
- [ ] Repeat offline workflow including backup file select or paste and reopening a focus timer.
- [ ] Production Android distribution needs a release signing key; keep it out of the repository. Use AAB for Play Store submission.

## iOS / iPadOS
- [ ] Verify simulator UX and touch layout, including iPad.
- [ ] Configure the actual app bundle identifier, Apple development team, appropriate certificates and provisioning profile on an authorized macOS/Xcode host.
- [ ] Build a signed device app or archive; distribute through TestFlight or App Store after account and privacy requirements are satisfied. No unsigned simulator binary is a device IPA.
- [ ] Repeat offline workflow on a physical iPhone/iPad.

## Production acceptance
- [ ] Resolve all reproducible defects, complete device testing, audit accessibility, check data recovery and packaging.
- [ ] Verify installed version, signing identity, package hashes, licensing and store metadata.
- [ ] Publish only after owner approval. Do not commit real records, backups, certificates, keys or credentials.
