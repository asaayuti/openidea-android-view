# Android View for OpenIDEA

An [OpenIDEA](https://github.com/l0ng-ai/openidea) plugin that adds an **Android Studio–style project tree** tool window to the left sidebar.

## Structure

- **`manifests`** — `AndroidManifest.xml` (plus variant manifests when present)
- **`kotlin+java`** — source files from `src/main/{kotlin,java}` and test source sets, grouped by package
- **`res`** — resource subdirectories (`drawable`, `layout`, `values`, etc.)
- **`Gradle Scripts`** — root & module `build.gradle(.kts)`, `settings.gradle(.kts)`, `gradle.properties`, `gradle/libs.versions.toml`, `gradle-wrapper.properties`, `local.properties`, and `proguard-rules.pro`

Double-click (or press `Enter`) on any file to open it directly in the OpenIDEA editor.

## Permissions

- `project.read` (**Low risk**) — reads file paths in the open project (respects `.gitignore` and skips `build/`, `.gradle/`, `.idea/`, `.openidea/`).

## Install

1. Download `sayuti.android-view-0.1.0.oiplugin` from the [Releases](https://github.com/asaayuti/openidea-android-view/releases) page.
2. In OpenIDEA, go to **Settings › Plugins** and install it from disk.
3. Approve the `project.read` permission when prompted.
4. Click the **Android** icon on the left sidebar to open the tool window.

## Build from source

Requires Rust (with the `wasm32-wasip2` target) and the [`openidea-plugin`](https://github.com/l0ng-ai/openidea/releases) CLI:

```sh
cargo test
openidea-plugin build
openidea-plugin pack --out dist/sayuti.android-view-0.1.0.oiplugin
```

To develop locally against OpenIDEA:

```sh
openidea-plugin link .
```

Then open **Settings › Plugins** in OpenIDEA and allow `project.read`.

## Design note: Tool Window vs. Project View Pane

OpenIDEA API 1.21 introduces `[[contributes.projectViewPanes]]` (`wit/project-view.wit`), which adds a custom pane to the built-in **Project** dropdown. However, its `modify_children` hook operates strictly on the **direct children** of each real directory and keeps omitted native children in place — it cannot flatten nested paths like `app/src/main/res` or `app/src/main/AndroidManifest.xml` up to the module root.

This plugin intentionally uses a dedicated `[[contributes.views]]` tool window instead so it can present the full Android Studio layout (`manifests`, `kotlin+java`, `res`, and `Gradle Scripts`) at the top level.
