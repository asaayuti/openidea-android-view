# Project Guidelines

## Versioning & Releases

- **Do not bump the version on every commit.** Keep the current version during local development, experiments, refactors, doc updates, and test additions (the plugin is loaded locally via `openidea-plugin link`).
- **Bump the version once when cutting a release** (building/packing a new `.oiplugin`, creating a GitHub Release, or updating the OpenIDEA Marketplace).
- Follow Semantic Versioning (`MAJOR.MINOR.PATCH`):
  - **Patch** (e.g. `0.1.11` → `0.1.12`): small bug fixes, UI/spacing tweaks, copy fixes.
  - **Minor** (e.g. `0.1.11` → `0.2.0`): meaningful new features or new capabilities (e.g. `events`).
  - **Major** (e.g. `0.x.y` → `1.0.0`): first stable release or breaking changes.
- When bumping for release, update together:
  - `Cargo.toml` (`[package].version`)
  - `plugin.toml` (`version` and `change-notes`)
  - Rebuild `Cargo.lock` / `dist/plugin.wasm` and pack `.oiplugin`.

## Build & Verify

- Ensure rustup's toolchain is first on `PATH` when building for `wasm32-wasip2` (system `/usr/bin/cargo` may lack the target):
  ```sh
  export PATH="$HOME/.cargo/bin:$PATH"
  cargo test
  node --check web/app.js
  openidea-plugin build
  openidea-plugin check .
  ```
- Before assuming an OpenIDEA plugin API limitation, verify against OpenIDEA's `wit/`, `sdk/rust/openidea-plugin/`, and `docs/` (see `NOTES.md`).
