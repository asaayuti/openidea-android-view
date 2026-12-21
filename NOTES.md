# Design Notes

## Tool Window (`[[contributes.views]]`) vs. Project View Pane (`[[contributes.projectViewPanes]]`)

OpenIDEA API 1.21 introduces `[[contributes.projectViewPanes]]` (`wit/project-view.wit`), which allows a plugin to add a custom pane directly to the built-in **Project** tool window dropdown.

However, `project-view-provider`'s `modify_children` hook operates strictly on the **direct children** of each real directory and keeps omitted native children in place — it cannot flatten nested paths like `app/src/main/res` or `app/src/main/AndroidManifest.xml` up to the module root.

Because of this limitation, **Android View** intentionally uses a dedicated `[[contributes.views]]` tool window instead so it can present the full Android Studio layout at the top level:

- `manifests` (`AndroidManifest.xml`, plus variant manifests)
- `kotlin+java` (`src/main/{kotlin,java}` and test source sets, grouped by package)
- `res` (`drawable`, `layout`, `values`, etc.)
- `Gradle Scripts` (`build.gradle(.kts)`, `settings.gradle(.kts)`, `gradle.properties`, `gradle/libs.versions.toml`, `gradle-wrapper.properties`, `local.properties`, `proguard-rules.pro`)
- Double-click / `Enter` on any file opens it directly in the OpenIDEA editor.

## Lesson learned (2026-12-21)

Always check OpenIDEA's `wit/` definitions and `plugins/README.md` before assuming a plugin capability does not exist due to the WebAssembly sandbox.

## Tool window header & options menu limits (OpenIDEA v0.1.62)

1. **Three-dot (`⋮`) Options menu cannot be modified by plugins:**
   The `View Mode`, `Move To`, `Maximize`, and `Hide` menu is owned by the OpenIDEA host workbench. `[[contributes.menus]]` does not expose a tool window header/options menu location. Supported alternatives for plugin actions are:
   - Toolbar buttons rendered directly below the header (`View::button(...)`)
   - Item context menu (`menu = "viewItem.context"`, `view = "android-project"`)
   - Plugin Settings pages (`[contributes.settings]`)

2. **Icon buttons to the left of `⋮`:**
   - **Native `Body::Tree` views:** Not supported — the header bar is host-controlled and only displays the title (or group tabs). Plugin buttons always render in the toolbar row below the header.
   - **Web views with `header = "none"` (API `^1.3`):** Supported as a workaround. OpenIDEA replaces the standard header with top-right corner actions (`64px × 34px`, exposing `--openidea-corner-inset-width` and `--openidea-corner-inset-height`), allowing custom header buttons next to `⋮`. Trade-off: the entire tree UI must be re-implemented in HTML/JS instead of using OpenIDEA's native `Tree` component.
