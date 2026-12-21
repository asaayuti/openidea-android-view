//! Pure Android Studio-style tree builder.

use std::collections::{BTreeMap, BTreeSet};

use openidea_plugin::views::TreeItem;

const FILE_KEY_PREFIX: &str = "file:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidModule {
    /// Module path relative to project root (e.g. `"app"` or `"feature/home"` or `""` for root).
    pub path: String,
    pub manifests: Vec<(String, String)>, // (display_label, rel_path)
    /// package_name -> list of (file_name, rel_path)
    pub sources: BTreeMap<String, Vec<(String, String)>>,
    /// test package_name -> list of (file_name, rel_path)
    pub test_sources: BTreeMap<String, Vec<(String, String)>>,
    /// res subdir (e.g. `"drawable"`, `"values"`) -> list of (file_name, rel_path)
    pub res: BTreeMap<String, Vec<(String, String)>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidTreeModel {
    pub modules: Vec<AndroidModule>,
    pub gradle_scripts: Vec<(String, String, String)>, // (label, detail, rel_path)
}

pub fn file_path_from_key(key: &str) -> Option<&str> {
    key.strip_prefix(FILE_KEY_PREFIX)
}

fn norm(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").trim_start_matches('/').to_string()
}

fn is_ignored(rel: &str) -> bool {
    rel.split('/').any(|seg| matches!(seg, ".git" | ".gradle" | ".idea" | ".openidea" | "build"))
}

/// Detect Android modules and group project files into Android Studio sections.
/// Strips `project_root` from absolute paths returned by the host.
pub fn build_model_with_root(paths: &[String], project_root: &str) -> AndroidTreeModel {
    let root_norm = norm(project_root);
    let root_prefix = if root_norm.is_empty() {
        String::new()
    } else {
        format!("{}/", root_norm.trim_end_matches('/'))
    };

    let mut clean: Vec<String> = paths
        .iter()
        .map(|p| {
            let n = norm(p);
            if !root_prefix.is_empty() {
                if let Some(stripped) = n.strip_prefix(&root_prefix) {
                    return stripped.to_string();
                }
            }
            n
        })
        .filter(|p| !p.is_empty() && !is_ignored(p))
        .collect();
    clean.sort();
    clean.dedup();

    // Discover module roots from `src/main/AndroidManifest.xml` or `src/main/` or `build.gradle(.kts)`.
    let mut module_roots: BTreeSet<String> = BTreeSet::new();
    for p in &clean {
        if let Some(prefix) = p.strip_suffix("/src/main/AndroidManifest.xml") {
            module_roots.insert(prefix.to_string());
        } else if p == "src/main/AndroidManifest.xml" {
            module_roots.insert(String::new());
        }
    }

    // Fallback: any folder containing `src/main/kotlin` or `src/main/java` or `src/main/res`.
    if module_roots.is_empty() {
        for p in &clean {
            for marker in ["/src/main/kotlin/", "/src/main/java/", "/src/main/res/"] {
                if let Some((prefix, _)) = p.split_once(marker) {
                    module_roots.insert(prefix.to_string());
                }
            }
        }
    }

    let mut modules_map: BTreeMap<String, AndroidModule> = BTreeMap::new();
    for root in &module_roots {
        modules_map.insert(
            root.clone(),
            AndroidModule {
                path: root.clone(),
                manifests: Vec::new(),
                sources: BTreeMap::new(),
                test_sources: BTreeMap::new(),
                res: BTreeMap::new(),
            },
        );
    }

    let mut gradle_scripts: Vec<(String, String, String)> = Vec::new();

    for rel in &clean {
        let file_name = rel.rsplit('/').next().unwrap_or(rel);

        // Gradle scripts section (matches Android Studio's grouping)
        if rel == "build.gradle.kts" || rel == "build.gradle" {
            gradle_scripts.push((file_name.into(), "Project".into(), rel.clone()));
            continue;
        }
        if rel == "settings.gradle.kts" || rel == "settings.gradle" {
            gradle_scripts.push((file_name.into(), "Project Settings".into(), rel.clone()));
            continue;
        }
        if rel == "gradle.properties" {
            gradle_scripts.push((file_name.into(), "Project Properties".into(), rel.clone()));
            continue;
        }
        if rel == "local.properties" {
            gradle_scripts.push((file_name.into(), "SDK Location".into(), rel.clone()));
            continue;
        }
        if rel == "gradle/libs.versions.toml" {
            gradle_scripts.push((file_name.into(), "Gradle Version Catalog".into(), rel.clone()));
            continue;
        }
        if rel == "gradle/wrapper/gradle-wrapper.properties" {
            gradle_scripts.push((file_name.into(), "Gradle Version".into(), rel.clone()));
            continue;
        }
        if rel == "gradle/gradle-daemon-jvm.properties" {
            gradle_scripts.push((file_name.into(), "Gradle Daemon JVM".into(), rel.clone()));
            continue;
        }
        if let Some(mod_path) = rel.strip_suffix("/build.gradle.kts").or_else(|| rel.strip_suffix("/build.gradle")) {
            let mod_label = format!("Module :{}", mod_path.replace('/', ":"));
            gradle_scripts.push((file_name.into(), mod_label, rel.clone()));
            continue;
        }
        if let Some(mod_path) = rel.strip_suffix("/proguard-rules.pro") {
            let mod_label = format!("ProGuard Rules for :{}", mod_path.replace('/', ":"));
            gradle_scripts.push((file_name.into(), mod_label, rel.clone()));
            continue;
        }

        // Assign to the longest matching module root.
        let Some((mod_root, inside)) = match_module(&module_roots, rel) else {
            continue;
        };
        let Some(module) = modules_map.get_mut(&mod_root) else {
            continue;
        };

        // Manifests
        if let Some(rest) = inside.strip_prefix("src/") {
            if let Some((source_set, after_set)) = rest.split_once('/') {
                if after_set == "AndroidManifest.xml" {
                    let label = if source_set == "main" {
                        "AndroidManifest.xml".to_string()
                    } else {
                        format!("AndroidManifest.xml ({source_set})")
                    };
                    module.manifests.push((label, rel.clone()));
                    continue;
                }

                // Sources: kotlin / java
                if let Some(src_rel) = after_set
                    .strip_prefix("kotlin/")
                    .or_else(|| after_set.strip_prefix("java/"))
                {
                    let (pkg, fname) = match src_rel.rsplit_once('/') {
                        Some((dir, name)) => (dir.replace('/', "."), name.to_string()),
                        None => ("(default)".to_string(), src_rel.to_string()),
                    };
                    if source_set == "main" {
                        module.sources.entry(pkg).or_default().push((fname, rel.clone()));
                    } else if source_set == "test" || source_set == "androidTest" {
                        let labeled_pkg = format!("{pkg} ({source_set})");
                        module.test_sources.entry(labeled_pkg).or_default().push((fname, rel.clone()));
                    } else {
                        let labeled_pkg = format!("{pkg} ({source_set})");
                        module.sources.entry(labeled_pkg).or_default().push((fname, rel.clone()));
                    }
                    continue;
                }

                // Resources: res/<type>/<file>
                if source_set == "main" {
                    if let Some(res_rel) = after_set.strip_prefix("res/") {
                        let (group, fname) = match res_rel.split_once('/') {
                            Some((dir, name)) => (dir.to_string(), name.to_string()),
                            None => ("res".to_string(), res_rel.to_string()),
                        };
                        module.res.entry(group).or_default().push((fname, rel.clone()));
                    }
                }
            }
        }
    }

    // Sort Gradle scripts consistently: Project build, Module builds, ProGuard, settings, properties, catalog, wrapper
    gradle_scripts.sort_by(|a, b| gradle_rank(&a.0, &a.1).cmp(&gradle_rank(&b.0, &b.1)).then(a.1.cmp(&b.1)));

    AndroidTreeModel {
        modules: modules_map.into_values().collect(),
        gradle_scripts,
    }
}

fn gradle_rank(name: &str, detail: &str) -> u8 {
    if name.starts_with("build.gradle") && detail == "Project" {
        0
    } else if name.starts_with("build.gradle") {
        1
    } else if name.starts_with("proguard-rules") {
        2
    } else if name.starts_with("settings.gradle") {
        3
    } else if name == "gradle.properties" {
        4
    } else if name == "libs.versions.toml" {
        5
    } else if name == "gradle-wrapper.properties" {
        6
    } else if name == "local.properties" {
        7
    } else {
        8
    }
}

fn match_module(module_roots: &BTreeSet<String>, rel: &str) -> Option<(String, String)> {
    let mut best: Option<&str> = None;
    for root in module_roots {
        if root.is_empty() {
            if best.is_none() {
                best = Some(root.as_str());
            }
        } else if rel.starts_with(&format!("{root}/")) {
            if best.is_none_or(|b| root.len() > b.len()) {
                best = Some(root.as_str());
            }
        }
    }
    let root = best?;
    let inside = if root.is_empty() {
        rel.to_string()
    } else {
        rel[root.len() + 1..].to_string()
    };
    Some((root.to_string(), inside))
}

/// Returns the default set of expanded folder keys for a newly scanned project.
pub fn default_expanded(model: &AndroidTreeModel) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for m in &model.modules {
        let mod_key = format!("mod:{}", if m.path.is_empty() { "root" } else { &m.path });
        set.insert(mod_key.clone());
        set.insert(format!("{mod_key}/manifests"));
        set.insert(format!("{mod_key}/src"));
        set.insert(format!("{mod_key}/res"));
    }
    if !model.gradle_scripts.is_empty() {
        set.insert("gradle".to_string());
    }
    set
}

/// Map a file path to its corresponding built-in OpenIDEA icon name.
pub fn icon_for_file(path: &str) -> &'static str {
    let lower = path.to_ascii_lowercase();
    let name = lower.rsplit('/').next().unwrap_or(&lower);

    if name == "androidmanifest.xml" {
        return "file-manifest";
    }
    if name.ends_with(".gradle.kts") {
        return "file-gradle-kts";
    }
    if name.ends_with(".gradle") {
        return "file-gradle";
    }
    if name.ends_with(".kt") {
        return "file-kotlin";
    }
    if name.ends_with(".kts") {
        return "file-kotlin-script";
    }
    if name.ends_with(".java") {
        return "file-java";
    }
    if name.ends_with(".xml") {
        return "file-xml";
    }
    if name.ends_with(".xsd") {
        return "file-xsd";
    }
    if name.ends_with(".toml") {
        return "file-toml";
    }
    if name.ends_with(".properties") {
        return "file-properties";
    }
    if name.ends_with(".pro") || name.ends_with(".cfg") {
        return "file-config";
    }
    if name.ends_with(".json") {
        return "file-json";
    }
    if name.ends_with(".yaml") || name.ends_with(".yml") {
        return "file-yaml";
    }
    if name.ends_with(".png")
        || name.ends_with(".jpg")
        || name.ends_with(".jpeg")
        || name.ends_with(".webp")
        || name.ends_with(".gif")
        || name.ends_with(".svg")
    {
        return "file-image";
    }
    if name.ends_with(".ttf") || name.ends_with(".otf") || name.ends_with(".woff") || name.ends_with(".woff2") {
        return "file-font";
    }
    if name.ends_with(".md") {
        return "file-md";
    }
    if name.ends_with(".txt") {
        return "file-text";
    }
    if name.ends_with(".proto") || name.ends_with(".aidl") {
        return "file-proto";
    }
    if name.ends_with(".jar") || name.ends_with(".aar") || name.ends_with(".zip") {
        return "file-archive";
    }
    if name.ends_with(".so") || name.ends_with(".class") {
        return "file-binary";
    }
    "file"
}

/// Render the `AndroidTreeModel` into a flat list of `TreeItem`s honoring `expanded`.
pub fn render_tree(model: &AndroidTreeModel, expanded: &BTreeSet<String>) -> Vec<TreeItem> {
    let mut items = Vec::new();

    for m in &model.modules {
        let mod_name = if m.path.is_empty() {
            "app".to_string()
        } else {
            m.path.replace('/', ":")
        };
        let mod_key = format!("mod:{}", if m.path.is_empty() { "root" } else { &m.path });
        let mod_open = expanded.contains(&mod_key);
        items.push(TreeItem::new(&mod_key, &mod_name).icon("module").expandable(mod_open));

        if !mod_open {
            continue;
        }

        // manifests
        if !m.manifests.is_empty() {
            let k = format!("{mod_key}/manifests");
            let open = expanded.contains(&k);
            items.push(TreeItem::new(&k, "manifests").parent(&mod_key).icon("folder").expandable(open));
            if open {
                for (label, rel) in &m.manifests {
                    items.push(
                        TreeItem::new(&format!("{FILE_KEY_PREFIX}{rel}"), label)
                            .parent(&k)
                            .icon(icon_for_file(rel)),
                    );
                }
            }
        }

        // kotlin+java
        if !m.sources.is_empty() || !m.test_sources.is_empty() {
            let k = format!("{mod_key}/src");
            let open = expanded.contains(&k);
            items.push(TreeItem::new(&k, "kotlin+java").parent(&mod_key).icon("folder-source").expandable(open));
            if open {
                for (pkg, files) in &m.sources {
                    let pk = format!("{k}/pkg:{pkg}");
                    let pkg_open = expanded.contains(&pk);
                    items.push(
                        TreeItem::new(&pk, pkg)
                            .parent(&k)
                            .icon("package")
                            .detail(&files.len().to_string())
                            .expandable(pkg_open),
                    );
                    if pkg_open {
                        for (fname, rel) in files {
                            items.push(
                                TreeItem::new(&format!("{FILE_KEY_PREFIX}{rel}"), fname)
                                    .parent(&pk)
                                    .icon(icon_for_file(rel)),
                            );
                        }
                    }
                }
                for (pkg, files) in &m.test_sources {
                    let pk = format!("{k}/test:{pkg}");
                    let pkg_open = expanded.contains(&pk);
                    items.push(
                        TreeItem::new(&pk, pkg)
                            .parent(&k)
                            .icon("folder-test")
                            .detail(&files.len().to_string())
                            .expandable(pkg_open),
                    );
                    if pkg_open {
                        for (fname, rel) in files {
                            items.push(
                                TreeItem::new(&format!("{FILE_KEY_PREFIX}{rel}"), fname)
                                    .parent(&pk)
                                    .icon(icon_for_file(rel)),
                            );
                        }
                    }
                }
            }
        }

        // res
        if !m.res.is_empty() {
            let k = format!("{mod_key}/res");
            let open = expanded.contains(&k);
            items.push(TreeItem::new(&k, "res").parent(&mod_key).icon("folder-resources").expandable(open));
            if open {
                for (group, files) in &m.res {
                    let gk = format!("{k}/dir:{group}");
                    let group_open = expanded.contains(&gk);
                    items.push(
                        TreeItem::new(&gk, group)
                            .parent(&k)
                            .icon("folder")
                            .detail(&files.len().to_string())
                            .expandable(group_open),
                    );
                    if group_open {
                        for (fname, rel) in files {
                            items.push(
                                TreeItem::new(&format!("{FILE_KEY_PREFIX}{rel}"), fname)
                                    .parent(&gk)
                                    .icon(icon_for_file(rel)),
                            );
                        }
                    }
                }
            }
        }
    }

    // Gradle Scripts
    if !model.gradle_scripts.is_empty() {
        let gk = "gradle";
        let open = expanded.contains(gk);
        items.push(TreeItem::new(gk, "Gradle Scripts").icon("file-gradle").expandable(open));
        if open {
            for (label, detail, rel) in &model.gradle_scripts {
                items.push(
                    TreeItem::new(&format!("{FILE_KEY_PREFIX}{rel}"), label)
                        .parent(gk)
                        .icon(icon_for_file(rel))
                        .detail(detail),
                );
            }
        }
    }

    items
}
