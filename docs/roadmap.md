# Roadmap
## Goal 1 — Foundation
- Reconstruct source and migration from available handoff; preserve history only if original bundle is recovered.
- Initialize a public GitHub repository and verify published commits.
- Install dependencies, verify frontend build and tests, validate Rust and Tauri build with platform-specific prerequisites.
- Confirm all target platforms, and document any outstanding build/signing requirements.

## Goal 2 — Google Stitch
Design shared visual direction and adaptive desktop, tablet and mobile screens. Review navigation, keyboard shortcuts, touch interactions, light/dark modes, accessibility and empty/error states. Export and approve before implementation.

## Goal 3 onward — Incremental module implementation
Implement modules from requirements after UI/UX approval. Exact sequencing and acceptance criteria remain to be agreed, as the original detailed roadmap was unavailable. Add repository and integration tests, native device checks, migration/backup tests, and packaging/signing verification.

### Reconstruction verification
Dependency installation, TypeScript/Vite production build, two Vitest tests and four independent SQLite migration tests passed in a Linux workspace. Native Rust, desktop and mobile builds have not been verified here. The desktop CI workflow is intended to verify Windows and macOS on appropriate runners; successful CI results are required before calling them verified.
