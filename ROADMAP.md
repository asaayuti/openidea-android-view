# Roadmap & Improvement Ideas

## 1. UX & Workflow
- [ ] **Persist state via `host::storage`** — remember `compact_packages` and expanded folders across plugin reloads and IDE restarts.
- [ ] **Auto-refresh on file changes** — refresh the tree automatically when files are added, deleted, or renamed instead of requiring a manual Refresh click.
- [ ] **Item context menu (`viewItem.context`)** — right-click actions on tree items:
  - Copy Path / Copy Relative Path
  - Reveal in Project View (via `select-in` on the built-in `project` pane)
  - Toggle Compact Middle Packages
- [ ] **Support `assets/`, `jniLibs/`, and `shaders/`** source directories.
- [ ] **Consistent source-set ordering** — `main`, `test`, `androidTest`, then build-type/flavor source sets.

## 2. Android Studio Parity
- [ ] **Flatten Packages mode** — complement `Compact Middle Packages` with a flatten option.
- [ ] **Resource qualifier grouping** — group variants like `values/strings.xml` + `values-night/strings.xml` under a virtual `strings.xml` group.
- [ ] **Multi-module & nested module polish** — improve handling for `:core:ui`, `:feature:home`, Kotlin Multiplatform layouts, and `buildSrc/`.
- [ ] **Extra Gradle files** — detect additional `*.versions.toml` catalogs and Groovy `*.gradle` scripts cleanly.

## 3. Quality & Release Hygiene
- [ ] **Handle large projects beyond `MAX_FILES` (`4096`)** — show a truncation note or scan per module.
- [ ] **GitHub Actions CI** — run `cargo test` and `openidea-plugin build` on every push/PR.
- [ ] **README screenshot** — add a preview screenshot for the OpenIDEA Marketplace listing.
- [ ] **Broader unit tests** — cover multi-module layouts, Java-only & mixed Kotlin+Java modules, and Groovy Gradle projects.
