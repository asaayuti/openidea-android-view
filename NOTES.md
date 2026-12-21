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
