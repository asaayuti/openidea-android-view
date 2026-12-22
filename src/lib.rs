//! Android View: an OpenIDEA plugin providing an Android Studio-style
//! project tree tool window (`manifests`, `kotlin+java`, `res`, `Gradle Scripts`).

mod tree;

use std::collections::BTreeSet;

use openidea_plugin::views::{Body, View, ViewEvent, Viewport, Views};
use openidea_plugin::{Context, Error, Event, EventKind, FilesChanged, Invocation, Plugin, host, register_plugin};
use serde::{Deserialize, Serialize};

use crate::tree::{
    AndroidTreeModel, TreeRow, ancestor_keys_for_file, build_model_with_root, default_expanded,
    expand_subtree, file_key, file_path_from_key, is_ignored, relative_path, render_rows,
};

const VIEW_ID: &str = "android-project";
const MAX_FILES: u32 = 4096;

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
enum IncomingMessage {
    Ready,
    Refresh,
    SelectOpenedFile,
    ToggleCompact,
    ExpandSelected,
    CollapseAll,
    Select { key: String },
    Expand { key: String },
    Collapse { key: String },
    Activate { key: String },
}

#[derive(Debug, Serialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
enum OutgoingMessage {
    State {
        kind: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        message: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        items: Option<Vec<TreeRow>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<String>,
        compact: bool,
        #[serde(rename = "selectedKey")]
        selected_key: Option<String>,
        #[serde(rename = "revealKey", skip_serializing_if = "Option::is_none")]
        reveal_key: Option<String>,
    },
}

pub struct Main {
    cached_root: Option<String>,
    model: Option<AndroidTreeModel>,
    expanded: BTreeSet<String>,
    compact_packages: bool,
    selected_key: Option<String>,
    status_note: Option<String>,
}

impl Default for Main {
    fn default() -> Self {
        Self {
            cached_root: None,
            model: None,
            expanded: BTreeSet::new(),
            compact_packages: true,
            selected_key: None,
            status_note: None,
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

    fn state_message(&self, reveal_key: Option<String>) -> OutgoingMessage {
        let Some(model) = self.model.as_ref() else {
            return OutgoingMessage::State {
                kind: "message",
                message: Some("Open a project to use Android View.".into()),
                items: None,
                status: None,
                compact: self.compact_packages,
                selected_key: None,
                reveal_key: None,
            };
        };

        if model.modules.is_empty() && model.gradle_scripts.is_empty() {
            return OutgoingMessage::State {
                kind: "message",
                message: Some("No Android modules or Gradle scripts found in this project.".into()),
                items: None,
                status: None,
                compact: self.compact_packages,
                selected_key: None,
                reveal_key: None,
            };
        }

        let mod_count = model.modules.len();
        let script_count = model.gradle_scripts.len();
        let items = render_rows(model, &self.expanded, self.compact_packages);
        let status = match &self.status_note {
            Some(note) => note.clone(),
            None => format!(
                "{mod_count} module{} · {script_count} Gradle script{}",
                if mod_count == 1 { "" } else { "s" },
                if script_count == 1 { "" } else { "s" },
            ),
        };

        OutgoingMessage::State {
            kind: "tree",
            message: None,
            items: Some(items),
            status: Some(status),
            compact: self.compact_packages,
            selected_key: self.selected_key.clone(),
            reveal_key,
        }
    }

    fn push_state(&self, reveal_key: Option<String>) -> Result<(), Error> {
        let msg = self.state_message(reveal_key);
        let json = serde_json::to_string(&msg).map_err(|e| Error::Invalid(e.to_string()))?;
        host::post_view_message(VIEW_ID, &json)
    }

    fn select_opened_file(&mut self, ctx: &Invocation) -> Result<Option<String>, Error> {
        let Some(editor) = ctx.editor() else {
            self.status_note = Some("No active editor".into());
            return Ok(None);
        };
        if !self.ensure_model(ctx, false)? {
            return Ok(None);
        }
        let root = self.cached_root.clone().unwrap_or_default();
        let rel = relative_path(&editor.path(), &root);
        let file_name = rel.rsplit('/').next().unwrap_or(&rel);

        let found = self
            .model
            .as_ref()
            .and_then(|m| ancestor_keys_for_file(m, &rel, self.compact_packages));

        match found {
            Some(keys) => {
                for key in keys {
                    self.expanded.insert(key);
                }
                let fk = file_key(&rel);
                self.selected_key = Some(fk.clone());
                self.status_note = Some(format!("Located {file_name}"));
                Ok(Some(fk))
            }
            None => {
                self.status_note = Some(format!("{file_name} is not in Android view"));
                Ok(None)
            }
        }
    }

    fn expand_selected(&mut self, ctx: &Invocation) -> Result<(), Error> {
        if self.ensure_model(ctx, false)? {
            let key = self.selected_key.clone();
            match key {
                Some(sel) if file_path_from_key(&sel).is_some() => {
                    self.status_note = Some("Select a folder to expand".into());
                }
                Some(sel) => {
                    if let Some(model) = self.model.as_ref() {
                        if expand_subtree(model, &sel, self.compact_packages, &mut self.expanded) {
                            self.status_note = None;
                        } else {
                            self.status_note = Some("Select a folder to expand".into());
                        }
                    }
                }
                None => {
                    self.status_note = Some("Select a folder first".into());
                }
            }
        }
        Ok(())
    }

    fn handle_message(&mut self, text: &str, ctx: &Invocation) -> Result<(), Error> {
        let Ok(msg) = serde_json::from_str::<IncomingMessage>(text) else {
            return Ok(());
        };
        match msg {
            IncomingMessage::Ready => {
                self.ensure_model(ctx, false)?;
                self.push_state(None)?;
            }
            IncomingMessage::Refresh => {
                self.status_note = None;
                self.ensure_model(ctx, true)?;
                self.push_state(None)?;
            }
            IncomingMessage::SelectOpenedFile => {
                let reveal = self.select_opened_file(ctx)?;
                self.push_state(reveal)?;
            }
            IncomingMessage::ToggleCompact => {
                self.status_note = None;
                self.compact_packages = !self.compact_packages;
                self.push_state(None)?;
            }
            IncomingMessage::ExpandSelected => {
                self.expand_selected(ctx)?;
                self.push_state(None)?;
            }
            IncomingMessage::CollapseAll => {
                self.status_note = None;
                self.expanded.clear();
                self.push_state(None)?;
            }
            IncomingMessage::Select { key } => {
                self.selected_key = Some(key);
            }
            IncomingMessage::Expand { key } => {
                self.selected_key = Some(key.clone());
                self.expanded.insert(key);
                self.push_state(None)?;
            }
            IncomingMessage::Collapse { key } => {
                self.selected_key = Some(key.clone());
                collapse_with_descendants(&mut self.expanded, &key);
                self.push_state(None)?;
            }
            IncomingMessage::Activate { key } => {
                self.selected_key = Some(key.clone());
                if let Some(path) = file_path_from_key(&key) {
                    host::open_location(path, 0, 0)?;
                } else if self.expanded.contains(&key) {
                    collapse_with_descendants(&mut self.expanded, &key);
                    self.push_state(None)?;
                } else {
                    self.expanded.insert(key);
                    self.push_state(None)?;
                }
            }
        }
        Ok(())
    }
}

impl Plugin for Main {
    fn activate(&mut self, _ctx: &Context) -> Result<(), Error> {
        let _ = host::subscribe(EventKind::FilesChanged);
        Ok(())
    }

    fn handle_events(&mut self, events: &[Event], ctx: &Invocation) {
        let Some(project) = ctx.project() else {
            return;
        };
        let Ok(root) = project.root() else {
            return;
        };
        let needs_refresh = events.iter().any(|event| match event {
            Event::FilesChanged(change) => has_relevant_tree_change(change, &root),
            _ => false,
        });
        if needs_refresh && self.ensure_model(ctx, true).is_ok() {
            self.status_note = None;
            let _ = self.push_state(None);
        }
    }

    fn run_command(&mut self, id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        match id {
            "refresh" => {
                self.status_note = None;
                self.ensure_model(ctx, true)?;
                let _ = self.push_state(None);
                Ok(None)
            }
            "reveal" => {
                host::reveal_view(VIEW_ID)?;
                Ok(None)
            }
            "select-opened-file" => {
                let reveal = self.select_opened_file(ctx)?;
                let _ = host::reveal_view(VIEW_ID);
                let _ = self.push_state(reveal);
                Ok(None)
            }
            _ => Err(format!("unknown command {id}").into()),
        }
    }
}

impl Views for Main {
    fn render(&mut self, view: &str, _viewport: Option<Viewport>, _ctx: &Invocation) -> Result<View, Error> {
        if view != VIEW_ID {
            return Err(format!("unknown view {view}").into());
        }
        Ok(View::new(Body::Message("Android View".into())))
    }

    fn handle(&mut self, view: &str, event: ViewEvent, ctx: &Invocation) -> Result<(), Error> {
        if view != VIEW_ID {
            return Ok(());
        }
        match event {
            ViewEvent::Message(text) => self.handle_message(&text, ctx)?,
            ViewEvent::Button(id) => match id.as_str() {
                "refresh" => {
                    self.status_note = None;
                    self.ensure_model(ctx, true)?;
                    let _ = self.push_state(None);
                }
                "select-opened-file" => {
                    let reveal = self.select_opened_file(ctx)?;
                    let _ = self.push_state(reveal);
                }
                "collapse-all" => {
                    self.status_note = None;
                    self.expanded.clear();
                    let _ = self.push_state(None);
                }
                "toggle-compact" => {
                    self.status_note = None;
                    self.compact_packages = !self.compact_packages;
                    let _ = self.push_state(None);
                }
                "expand-selected" => {
                    self.expand_selected(ctx)?;
                    let _ = self.push_state(None);
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
}

fn has_relevant_tree_change(change: &FilesChanged, project_root: &str) -> bool {
    change
        .created
        .iter()
        .chain(change.removed.iter())
        .any(|p| {
            let rel = relative_path(p, project_root);
            !rel.is_empty() && !is_ignored(&rel)
        })
}

fn collapse_with_descendants(expanded: &mut BTreeSet<String>, key: &str) {
    let prefix = format!("{key}/");
    expanded.retain(|k| k != key && !k.starts_with(&prefix));
}

register_plugin!(Main, views);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::render_tree;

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

    #[test]
    fn locates_opened_file_ancestors_in_compact_and_nested_modes() {
        let model = build_model_with_root(&sample_files(), "");

        // Compact mode: id.sayuti.tagihanku -> ui.bills
        let compact_keys = ancestor_keys_for_file(
            &model,
            "app/src/main/kotlin/id/sayuti/tagihanku/ui/bills/SummaryScreen.kt",
            true,
        )
        .unwrap();
        assert_eq!(
            compact_keys,
            vec![
                "mod:app",
                "mod:app/src",
                "mod:app/src/id/sayuti/tagihanku",
                "mod:app/src/id/sayuti/tagihanku/ui/bills",
            ]
        );

        // Nested mode: id -> sayuti -> tagihanku -> ui -> bills
        let nested_keys = ancestor_keys_for_file(
            &model,
            "app/src/main/kotlin/id/sayuti/tagihanku/ui/bills/SummaryScreen.kt",
            false,
        )
        .unwrap();
        assert_eq!(
            nested_keys,
            vec![
                "mod:app",
                "mod:app/src",
                "mod:app/src/id",
                "mod:app/src/id/sayuti",
                "mod:app/src/id/sayuti/tagihanku",
                "mod:app/src/id/sayuti/tagihanku/ui",
                "mod:app/src/id/sayuti/tagihanku/ui/bills",
            ]
        );

        // Manifest, res, test, gradle scripts
        assert_eq!(
            ancestor_keys_for_file(&model, "app/src/main/AndroidManifest.xml", true).unwrap(),
            vec!["mod:app", "mod:app/manifests"]
        );
        assert_eq!(
            ancestor_keys_for_file(&model, "app/src/main/res/values/strings.xml", true).unwrap(),
            vec!["mod:app", "mod:app/res", "mod:app/res/values"]
        );
        assert_eq!(
            ancestor_keys_for_file(&model, "app/src/test/kotlin/id/sayuti/tagihanku/SummaryTest.kt", true).unwrap(),
            vec!["mod:app", "mod:app/src", "mod:app/src/set:test/id/sayuti/tagihanku"]
        );
        assert_eq!(
            ancestor_keys_for_file(&model, "settings.gradle.kts", true).unwrap(),
            vec!["gradle"]
        );
    }

    #[test]
    fn expands_selected_folder_subtree_only() {
        let model = build_model_with_root(&sample_files(), "");
        let mut expanded = BTreeSet::new();

        // Expanding res should expand res and its child dirs, NOT kotlin or gradle
        assert!(expand_subtree(&model, "mod:app/res", true, &mut expanded));
        assert!(expanded.contains("mod:app/res"));
        assert!(expanded.contains("mod:app/res/drawable"));
        assert!(expanded.contains("mod:app/res/values"));
        assert!(!expanded.contains("mod:app/src"));
        assert!(!expanded.contains("gradle"));

        // Expanding a compact package expands its nested descendants too
        assert!(expand_subtree(&model, "mod:app/src/id/sayuti/tagihanku", true, &mut expanded));
        assert!(expanded.contains("mod:app/src/id/sayuti/tagihanku"));
        assert!(expanded.contains("mod:app/src/id/sayuti/tagihanku/ui/bills"));
    }

    #[test]
    fn collapsing_folder_clears_open_descendants() {
        let mut expanded: BTreeSet<String> = [
            "mod:app",
            "mod:app/src",
            "mod:app/src/id/sayuti/tagihanku",
            "mod:app/src/id/sayuti/tagihanku/ui",
            "mod:app/src/id/sayuti/tagihanku/ui/bills",
            "mod:app/res",
            "mod:app/res/values",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        collapse_with_descendants(&mut expanded, "mod:app/src/id/sayuti/tagihanku/ui");
        assert!(!expanded.contains("mod:app/src/id/sayuti/tagihanku/ui"));
        assert!(!expanded.contains("mod:app/src/id/sayuti/tagihanku/ui/bills"));
        assert!(expanded.contains("mod:app/src/id/sayuti/tagihanku"));
        assert!(expanded.contains("mod:app/res/values"));
    }

    #[test]
    fn serializes_state_and_parses_incoming_messages() {
        let model = build_model_with_root(&sample_files(), "");
        let expanded = default_expanded(&model);
        let plugin = Main {
            cached_root: Some("/project".into()),
            model: Some(model),
            expanded,
            compact_packages: true,
            selected_key: Some(file_key("app/src/main/AndroidManifest.xml")),
            status_note: Some("Located AndroidManifest.xml".into()),
        };

        let json = serde_json::to_value(plugin.state_message(Some(file_key("app/src/main/AndroidManifest.xml")))).unwrap();
        assert_eq!(json["op"], "state");
        assert_eq!(json["kind"], "tree");
        assert_eq!(json["compact"], true);
        assert_eq!(json["selectedKey"], "file:app/src/main/AndroidManifest.xml");
        assert_eq!(json["revealKey"], "file:app/src/main/AndroidManifest.xml");
        assert_eq!(json["status"], "Located AndroidManifest.xml");
        assert!(json["items"].as_array().unwrap().iter().any(|i| i["label"] == "id.sayuti.tagihanku"));

        let parsed: IncomingMessage = serde_json::from_str(r#"{"op":"select-opened-file"}"#).unwrap();
        assert!(matches!(parsed, IncomingMessage::SelectOpenedFile));
        let parsed: IncomingMessage = serde_json::from_str(r#"{"op":"expand","key":"mod:app/res"}"#).unwrap();
        assert!(matches!(parsed, IncomingMessage::Expand { key } if key == "mod:app/res"));
        let parsed: IncomingMessage = serde_json::from_str(r#"{"op":"activate","key":"file:settings.gradle.kts"}"#).unwrap();
        assert!(matches!(parsed, IncomingMessage::Activate { key } if key == "file:settings.gradle.kts"));
    }

    #[test]
    fn filters_relevant_file_changes_for_auto_refresh() {
        let root = "/home/user/project";

        let only_modified = FilesChanged {
            modified: vec![format!("{root}/app/src/main/kotlin/MainActivity.kt")],
            ..Default::default()
        };
        assert!(!has_relevant_tree_change(&only_modified, root));

        let ignored_build = FilesChanged {
            created: vec![format!("{root}/app/build/intermediates/foo.class")],
            removed: vec![format!("{root}/.gradle/cache.bin")],
            ..Default::default()
        };
        assert!(!has_relevant_tree_change(&ignored_build, root));

        let new_source = FilesChanged {
            created: vec![format!("{root}/app/src/main/kotlin/NewScreen.kt")],
            ..Default::default()
        };
        assert!(has_relevant_tree_change(&new_source, root));

        let deleted_res = FilesChanged {
            removed: vec!["app/src/main/res/drawable/old_icon.xml".into()],
            ..Default::default()
        };
        assert!(has_relevant_tree_change(&deleted_res, root));
    }
}
