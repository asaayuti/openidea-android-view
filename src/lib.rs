//! Android View: an OpenIDEA plugin providing an Android Studio-style
//! project tree tool window (`manifests`, `kotlin+java`, `res`, `Gradle Scripts`).

mod tree;

use std::collections::BTreeSet;

use openidea_plugin::views::{Body, Button, View, ViewEvent, Viewport, Views};
use openidea_plugin::{Error, Invocation, Plugin, host, register_plugin};

use crate::tree::{AndroidTreeModel, all_expanded, build_model_with_root, default_expanded, file_path_from_key, render_tree};

const VIEW_ID: &str = "android-project";
const MAX_FILES: u32 = 4096;

pub struct Main {
    cached_root: Option<String>,
    model: Option<AndroidTreeModel>,
    expanded: BTreeSet<String>,
    compact_packages: bool,
}

impl Default for Main {
    fn default() -> Self {
        Self {
            cached_root: None,
            model: None,
            expanded: BTreeSet::new(),
            compact_packages: true,
        }
    }
}

impl Main {
    fn ensure_model(&mut self, ctx: &Invocation, force_refresh: bool) -> Result<bool, Error> {
        let Some(project) = ctx.project() else {
            self.cached_root = None;
            self.model = None;
            return Ok(false);
        };
        let root = project.root()?;
        let root_changed = self.cached_root.as_deref() != Some(root.as_str());
        if force_refresh || root_changed || self.model.is_none() {
            let files = project.find_files("**/*", MAX_FILES)?;
            let model = build_model_with_root(&files, &root);
            if root_changed || self.expanded.is_empty() {
                self.expanded = default_expanded(&model);
            }
            self.cached_root = Some(root);
            self.model = Some(model);
        }
        Ok(self.model.is_some())
    }
}

impl Plugin for Main {
    fn run_command(&mut self, id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        match id {
            "refresh" => {
                self.ensure_model(ctx, true)?;
                host::refresh_view(VIEW_ID);
                Ok(None)
            }
            "reveal" => {
                host::reveal_view(VIEW_ID)?;
                Ok(None)
            }
            _ => Err(format!("unknown command {id}").into()),
        }
    }
}

impl Views for Main {
    fn render(&mut self, view: &str, _viewport: Option<Viewport>, ctx: &Invocation) -> Result<View, Error> {
        if view != VIEW_ID {
            return Err(format!("unknown view {view}").into());
        }

        if !self.ensure_model(ctx, false)? {
            return Ok(View::new(Body::Message("Open a project to use Android View.".into()))
                .button(Button::new("refresh", "Refresh").icon("refresh")));
        }

        let Some(model) = self.model.as_ref() else {
            return Ok(View::new(Body::Message("Open a project to use Android View.".into()))
                .button(Button::new("refresh", "Refresh").icon("refresh")));
        };

        if model.modules.is_empty() && model.gradle_scripts.is_empty() {
            return Ok(
                View::new(Body::Message("No Android modules or Gradle scripts found in this project.".into()))
                    .button(Button::new("refresh", "Refresh").icon("refresh")),
            );
        }

        let mod_count = model.modules.len();
        let script_count = model.gradle_scripts.len();
        let items = render_tree(model, &self.expanded, self.compact_packages);
        let status = format!(
            "{mod_count} module{} · {script_count} Gradle script{}",
            if mod_count == 1 { "" } else { "s" },
            if script_count == 1 { "" } else { "s" },
        );

        let compact_label = if self.compact_packages {
            "Uncompact Middle Packages"
        } else {
            "Compact Middle Packages"
        };

        Ok(View::new(Body::Tree(items))
            .button(Button::new("refresh", "Refresh").icon("refresh"))
            .button(Button::new("toggle-compact", compact_label).icon("package"))
            .button(Button::new("expand-all", "Expand All").icon("expand"))
            .button(Button::new("collapse-all", "Collapse All").icon("collapse"))
            .status(&status))
    }

    fn handle(&mut self, view: &str, event: ViewEvent, ctx: &Invocation) -> Result<(), Error> {
        if view != VIEW_ID {
            return Ok(());
        }
        match event {
            ViewEvent::Button(id) => match id.as_str() {
                "refresh" => {
                    self.ensure_model(ctx, true)?;
                    host::refresh_view(VIEW_ID);
                }
                "collapse-all" => {
                    self.expanded.clear();
                    host::refresh_view(VIEW_ID);
                }
                "toggle-compact" => {
                    self.compact_packages = !self.compact_packages;
                    host::refresh_view(VIEW_ID);
                }
                "expand-all" => {
                    if self.ensure_model(ctx, false)? {
                        if let Some(model) = self.model.as_ref() {
                            self.expanded = all_expanded(model);
                        }
                    }
                    host::refresh_view(VIEW_ID);
                }
                _ => {}
            },
            ViewEvent::Expand(key) => {
                self.expanded.insert(key);
                host::refresh_view(VIEW_ID);
            }
            ViewEvent::Collapse(key) => {
                self.expanded.remove(&key);
                host::refresh_view(VIEW_ID);
            }
            ViewEvent::Activate(key) => {
                if let Some(path) = file_path_from_key(&key) {
                    host::open_location(path, 0, 0)?;
                } else if self.expanded.contains(&key) {
                    self.expanded.remove(&key);
                    host::refresh_view(VIEW_ID);
                } else {
                    self.expanded.insert(key);
                    host::refresh_view(VIEW_ID);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

register_plugin!(Main, views);

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_files() -> Vec<String> {
        vec![
            "build.gradle.kts",
            "settings.gradle.kts",
            "gradle.properties",
            "local.properties",
            "gradle/libs.versions.toml",
            "gradle/wrapper/gradle-wrapper.properties",
            "app/build.gradle.kts",
            "app/proguard-rules.pro",
            "app/src/main/AndroidManifest.xml",
            "app/src/main/kotlin/id/sayuti/tagihanku/MainActivity.kt",
            "app/src/main/kotlin/id/sayuti/tagihanku/ui/bills/SummaryScreen.kt",
            "app/src/main/res/drawable/ic_launcher.xml",
            "app/src/main/res/values/strings.xml",
            "app/src/test/kotlin/id/sayuti/tagihanku/SummaryTest.kt",
            "app/build/intermediates/ignored/Foo.class",
        ]
        .into_iter()
        .map(String::from)
        .collect()
    }

    #[test]
    fn groups_android_module_and_gradle_scripts() {
        let model = build_model_with_root(&sample_files(), "");
        assert_eq!(model.modules.len(), 1);
        let app = &model.modules[0];
        assert_eq!(app.path, "app");
        assert_eq!(app.src_label(), "kotlin");
        assert_eq!(app.manifests.len(), 1);
        assert_eq!(app.manifests[0].0, "AndroidManifest.xml");
        assert!(app.main_src.dirs.contains_key("id"));
        assert!(app.main_src.dirs["id"].dirs.contains_key("sayuti"));
        assert!(app.main_src.dirs["id"].dirs["sayuti"].dirs.contains_key("tagihanku"));
        assert!(app.test_src.contains_key("test"));
        assert!(app.res.dirs.contains_key("drawable"));
        assert!(app.res.dirs.contains_key("values"));
        assert_eq!(model.gradle_scripts.len(), 8);

        let expanded = default_expanded(&model);
        let compact_items = render_tree(&model, &expanded, true);
        assert!(compact_items.iter().any(|i| i.label == "app"));
        assert!(compact_items.iter().any(|i| i.label == "manifests" && !i.expanded));
        assert!(compact_items.iter().any(|i| i.label == "kotlin" && i.expanded));
        assert!(compact_items.iter().any(|i| i.label == "id.sayuti.tagihanku" && i.expanded));
        assert!(compact_items.iter().any(|i| i.label == "MainActivity.kt"));
        assert!(compact_items.iter().any(|i| i.label == "id.sayuti.tagihanku" && i.detail.as_deref() == Some("(test)")));
        assert!(compact_items.iter().any(|i| i.label == "res" && !i.expanded));
        assert!(compact_items.iter().any(|i| i.label == "Gradle Scripts" && !i.expanded));

        let nested_items = render_tree(&model, &expanded, false);
        assert!(nested_items.iter().any(|i| i.label == "id" && i.expanded));
        assert!(nested_items.iter().any(|i| i.label == "sayuti" && i.expanded));
        assert!(nested_items.iter().any(|i| i.label == "tagihanku" && i.expanded));
        assert!(nested_items.iter().any(|i| i.label == "id" && i.detail.as_deref() == Some("(test)")));
    }

    #[test]
    fn strips_absolute_project_root_from_paths() {
        let root = "/home/sayuti/Documents/projects/android/tagihanku";
        let files: Vec<String> = sample_files()
            .into_iter()
            .map(|p| format!("{root}/{p}"))
            .collect();
        let model = build_model_with_root(&files, root);
        assert_eq!(model.modules.len(), 1);
        assert_eq!(model.modules[0].path, "app");
        assert_eq!(model.gradle_scripts.len(), 8);
    }

    #[test]
    fn ignores_build_and_hidden_dirs() {
        let files = vec![
            "app/build/generated/R.java".to_string(),
            ".gradle/cache.bin".to_string(),
            "app/src/main/AndroidManifest.xml".to_string(),
        ];
        let model = build_model_with_root(&files, "");
        assert_eq!(model.modules.len(), 1);
        assert!(model.modules[0].main_src.is_empty());
    }

    #[test]
    fn assigns_distinct_icons_by_file_type() {
        assert_eq!(tree::icon_for_file("app/src/main/AndroidManifest.xml"), "file-manifest");
        assert_eq!(tree::icon_for_file("app/src/main/kotlin/Main.kt"), "file-kotlin");
        assert_eq!(tree::icon_for_file("app/src/main/java/Main.java"), "file-java");
        assert_eq!(tree::icon_for_file("app/build.gradle.kts"), "file-gradle-kts");
        assert_eq!(tree::icon_for_file("app/build.gradle"), "file-gradle");
        assert_eq!(tree::icon_for_file("gradle/libs.versions.toml"), "file-toml");
        assert_eq!(tree::icon_for_file("gradle.properties"), "file-properties");
        assert_eq!(tree::icon_for_file("app/proguard-rules.pro"), "file-config");
        assert_eq!(tree::icon_for_file("app/src/main/res/values/strings.xml"), "file-xml");
        assert_eq!(tree::icon_for_file("app/src/main/res/drawable/logo.png"), "file-image");
    }
}
