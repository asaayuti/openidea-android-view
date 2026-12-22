# Android View for OpenIDEA

An [OpenIDEA](https://github.com/l0ng-ai/openidea) plugin that adds an **Android Studio–style project tree** tool window to the left sidebar.

## Features

- **`manifests`** — `AndroidManifest.xml` (plus variant manifests when present)
- **`kotlin` / `java` / `kotlin+java`** — auto-detected label, with source and test trees (`(test)`, `(androidTest)`)
- **View Options menu** — **Compact Middle Packages** (enabled by default), **Flatten Packages**, **Always Select Opened File**, and manual **Refresh**
- **Auto-refresh** — updates automatically when files or folders are added, deleted, or renamed (ignoring build/cache directories)
- **Persistent state** — remembers appearance options and expanded folders across reloads/restarts
- **Custom context menu** — right-click files (*Open*, *Copy Path*, *Copy Relative Path*), folders (*Expand / Collapse*, *Expand All in Folder*, *Collapse All*), or empty space (*Tree Appearance*, *Refresh*)
- **`res`** — resource subdirectories (`drawable`, `layout`, `values`, etc.)
- **`Gradle Scripts`** — root & module `build.gradle(.kts)`, `settings.gradle(.kts)`, `gradle.properties`, `gradle/libs.versions.toml`, `gradle-wrapper.properties`, `local.properties`, and `proguard-rules.pro`
- **Select Opened File** — toolbar button (`locate`) and command (`Android View: Select Opened File`) to expand, highlight, and scroll to the active editor file
- **Distinct icons** for every file and folder type
- Double-click (or press `Enter`) on any file to open it directly in the OpenIDEA editor

## Permissions

- `project.read` (**Low risk**) — reads file paths in the open project (respects `.gitignore` and skips `build/`, `.gradle/`, `.idea/`, `.openidea/`).
- `editor.read` (**Low risk**) — reads the active editor's path for **Select Opened File** and **Always Select Opened File**.
- `events` (**Low risk**) — observes filesystem changes for auto-refresh and editor focus changes for **Always Select Opened File**.
- `storage` (**Low risk**) — saves appearance preferences and expanded folder state per project.
- `clipboard` (**Optional, Medium risk**) — used only when clicking **Copy Path** or **Copy Relative Path** in the context menu.

## Install

1. Install from **Settings › Plugins › Marketplace** (once listed), or download the latest `.oiplugin` from the [Releases](https://github.com/asaayuti/openidea-android-view/releases/latest) page and install from disk.
2. Approve the `project.read` and `editor.read` permissions when prompted.
3. Click the **Android** icon on the left sidebar to open the tool window.

## Build from source

Requires Rust (with the `wasm32-wasip2` target) and the [`openidea-plugin`](https://github.com/l0ng-ai/openidea/releases) CLI:

```sh
cargo test
openidea-plugin build
openidea-plugin pack . --out dist/sayuti.android-view-0.1.9.oiplugin
```

To develop locally against OpenIDEA:

```sh
openidea-plugin link .
```

Then open **Settings › Plugins** in OpenIDEA and allow `project.read` and `editor.read`.

See [NOTES.md](NOTES.md) for design decisions (including why this plugin uses `[[contributes.views]]` instead of `[[contributes.projectViewPanes]]` and tool window header/menu limitations).

## License

[MIT](LICENSE)
