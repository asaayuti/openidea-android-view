//! Android Studio-style hierarchical tree builder.

use std::collections::{BTreeMap, BTreeSet};

use openidea_plugin::views::TreeItem;
use serde::Serialize;

const FILE_KEY_PREFIX: &str = "file:";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TreeRow {
    pub key: String,
    pub parent: Option<String>,
    pub label: String,
    pub icon: Option<String>,
    pub detail: Option<String>,
    pub expandable: bool,
    pub expanded: bool,
}

impl From<TreeRow> for TreeItem {
    fn from(row: TreeRow) -> Self {
        let mut item = TreeItem::new(&row.key, &row.label);
        if let Some(parent) = row.parent {
            item = item.parent(&parent);
        }
        if let Some(icon) = row.icon {
            item = item.icon(&icon);
        }
        if let Some(detail) = row.detail {
            item = item.detail(&detail);
        }
        if row.expandable {
            item = item.expandable(row.expanded);
        }
        item
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirNode {
    pub dirs: BTreeMap<String, DirNode>,
    pub files: Vec<(String, String)>, // (file_name, rel_path)
}

impl DirNode {
    pub fn is_empty(&self) -> bool {
        self.dirs.is_empty() && self.files.is_empty()
    }

    pub fn insert(&mut self, rel_within_root: &str, full_rel: &str) {
        let mut parts: Vec<&str> = rel_within_root.split('/').filter(|s| !s.is_empty()).collect();
        let Some(file_name) = parts.pop() else {
            return;
        };
        let mut cur = self;
        for seg in parts {
            cur = cur.dirs.entry(seg.to_string()).or_default();
        }
        cur.files.push((file_name.to_string(), full_rel.to_string()));
    }

    fn sort_files(&mut self) {
        self.files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then(a.0.cmp(&b.0)));
        for child in self.dirs.values_mut() {
            child.sort_files();
        }
    }

    /// Expand single-child package chain (e.g. `id` -> `sayuti` -> `tagihanku`) so
    /// the initial tree opens straight to the app's root package like Android Studio.
    fn expand_single_chain(&self, parent_key: &str, out: &mut BTreeSet<String>) {
        let mut cur = self;
        let mut key = parent_key.to_string();
        while cur.dirs.len() == 1 && cur.files.is_empty() {
            let (name, child) = cur.dirs.iter().next().unwrap();
            key = format!("{key}/{name}");
            out.insert(key.clone());
            cur = child;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidModule {
    /// Module path relative to project root (e.g. `"app"` or `"feature/home"` or `""` for root).
    pub path: String,
    pub has_kotlin: bool,
    pub has_java: bool,
    pub manifests: Vec<(String, String)>, // (display_label, rel_path)
    pub main_src: DirNode,
    /// source_set (e.g. `"test"`, `"androidTest"`) -> nested directory tree
    pub test_src: BTreeMap<String, DirNode>,
    pub res: DirNode,
}

impl AndroidModule {
    pub fn src_label(&self) -> &'static str {
        match (self.has_kotlin, self.has_java) {
            (true, false) => "kotlin",
            (false, true) => "java",
            _ => "kotlin+java",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidTreeModel {
    pub modules: Vec<AndroidModule>,
    pub gradle_scripts: Vec<(String, String, String)>, // (label, detail, rel_path)
}

pub fn file_key(rel_path: &str) -> String {
    format!("{FILE_KEY_PREFIX}{rel_path}")
}

pub fn file_path_from_key(key: &str) -> Option<&str> {
    key.strip_prefix(FILE_KEY_PREFIX)
}

/// Normalize a file path and strip `project_root` if it is inside the project.
pub fn relative_path(path: &str, project_root: &str) -> String {
    let root_norm = norm(project_root);
    let n = norm(path);
    if !root_norm.is_empty() {
        let prefix = format!("{}/", root_norm.trim_end_matches('/'));
        if let Some(stripped) = n.strip_prefix(&prefix) {
            return stripped.to_string();
        }
    }
    n
}

fn find_in_dir(
    node: &DirNode,
    parent_key: &str,
    target_rel: &str,
    compact: bool,
    ancestors: &mut Vec<String>,
) -> bool {
    if node.files.iter().any(|(_, rel)| rel == target_rel) {
        return true;
    }
    for (name, child) in &node.dirs {
        let ( _, key, target) = compact_chain(name, child, parent_key, compact);
        ancestors.push(key.clone());
        if find_in_dir(target, &key, target_rel, compact, ancestors) {
            return true;
        }
        ancestors.pop();
    }
    false
}

fn collect_flat_packages<'a>(
    node: &'a DirNode,
    parent_dot: &str,
    key_prefix: &str,
    out: &mut Vec<(String, String, &'a DirNode)>,
) {
    for (name, child) in &node.dirs {
        let dot = if parent_dot.is_empty() {
            name.clone()
        } else {
            format!("{parent_dot}.{name}")
        };
        if !child.files.is_empty() {
            let key = format!("{key_prefix}/flat:{dot}");
            out.push((dot.clone(), key, child));
        }
        collect_flat_packages(child, &dot, key_prefix, out);
    }
}

/// Return the exact list of folder keys that must be expanded to reveal `rel_path`.
pub fn ancestor_keys_for_file(
    model: &AndroidTreeModel,
    rel_path: &str,
    compact_packages: bool,
    flatten_packages: bool,
) -> Option<Vec<String>> {
    if model.gradle_scripts.iter().any(|(_, _, rel)| rel == rel_path) {
        return Some(vec!["gradle".to_string()]);
    }

    for m in &model.modules {
        let mk = module_key(&m.path);
        if m.manifests.iter().any(|(_, rel)| rel == rel_path) {
            return Some(vec![mk.clone(), format!("{mk}/manifests")]);
        }

        let src_key = format!("{mk}/src");
        if flatten_packages {
            if m.main_src.files.iter().any(|(_, rel)| rel == rel_path) {
                return Some(vec![mk.clone(), src_key]);
            }
            let mut flat = Vec::new();
            collect_flat_packages(&m.main_src, "", &src_key, &mut flat);
            for (_, key, node) in flat {
                if node.files.iter().any(|(_, rel)| rel == rel_path) {
                    return Some(vec![mk.clone(), src_key, key]);
                }
            }
            for (source_set, tree) in &m.test_src {
                if tree.files.iter().any(|(_, rel)| rel == rel_path) {
                    return Some(vec![mk.clone(), src_key]);
                }
                let key_prefix = format!("{src_key}/set:{source_set}");
                let mut flat_test = Vec::new();
                collect_flat_packages(tree, "", &key_prefix, &mut flat_test);
                for (_, key, node) in flat_test {
                    if node.files.iter().any(|(_, rel)| rel == rel_path) {
                        return Some(vec![mk.clone(), src_key, key]);
                    }
                }
            }
        } else {
            let mut ancestors = vec![mk.clone(), src_key.clone()];
            if find_in_dir(&m.main_src, &src_key, rel_path, compact_packages, &mut ancestors) {
                return Some(ancestors);
            }

            for (source_set, tree) in &m.test_src {
                let key_prefix = format!("{src_key}/set:{source_set}");
                let mut test_ancestors = vec![mk.clone(), src_key.clone()];
                for (name, child) in &tree.dirs {
                    let (_, key, target) = compact_chain(name, child, &key_prefix, compact_packages);
                    test_ancestors.push(key.clone());
                    if find_in_dir(target, &key, rel_path, compact_packages, &mut test_ancestors) {
                        return Some(test_ancestors);
                    }
                    test_ancestors.pop();
                }
                if tree.files.iter().any(|(_, rel)| rel == rel_path) {
                    return Some(test_ancestors);
                }
            }
        }

        let res_key = format!("{mk}/res");
        let mut res_ancestors = vec![mk, res_key.clone()];
        if find_in_dir(&m.res, &res_key, rel_path, false, &mut res_ancestors) {
            return Some(res_ancestors);
        }
    }

    None
}

fn norm(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").trim_start_matches('/').to_string()
}

pub fn is_ignored(rel: &str) -> bool {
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

    // Discover module roots from `src/main/AndroidManifest.xml`.
    let mut module_roots: BTreeSet<String> = BTreeSet::new();
    for p in &clean {
        if let Some(prefix) = p.strip_suffix("/src/main/AndroidManifest.xml") {
            module_roots.insert(prefix.to_string());
        } else if p == "src/main/AndroidManifest.xml" {
            module_roots.insert(String::new());
        }
    }

    // Fallback: any folder containing `src/main/kotlin`, `src/main/java`, or `src/main/res`.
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
                has_kotlin: false,
                has_java: false,
                manifests: Vec::new(),
                main_src: DirNode::default(),
                test_src: BTreeMap::new(),
                res: DirNode::default(),
            },
        );
    }

    let mut gradle_scripts: Vec<(String, String, String)> = Vec::new();

    for rel in &clean {
        let file_name = rel.rsplit('/').next().unwrap_or(rel);

        // Gradle scripts section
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

        // Assign to longest matching module root.
        let Some((mod_root, inside)) = match_module(&module_roots, rel) else {
            continue;
        };
        let Some(module) = modules_map.get_mut(&mod_root) else {
            continue;
        };

        if let Some(rest) = inside.strip_prefix("src/") {
            if let Some((source_set, after_set)) = rest.split_once('/') {
                // Manifests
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
                let (lang_is_kotlin, src_rel) = if let Some(s) = after_set.strip_prefix("kotlin/") {
                    (true, Some(s))
                } else if let Some(s) = after_set.strip_prefix("java/") {
                    (false, Some(s))
                } else {
                    (false, None)
                };

                if let Some(src_rel) = src_rel {
                    if lang_is_kotlin {
                        module.has_kotlin = true;
                    } else {
                        module.has_java = true;
                    }

                    if source_set == "main" {
                        module.main_src.insert(src_rel, rel);
                    } else {
                        module.test_src.entry(source_set.to_string()).or_default().insert(src_rel, rel);
                    }
                    continue;
                }

                // Resources
                if source_set == "main" {
                    if let Some(res_rel) = after_set.strip_prefix("res/") {
                        module.res.insert(res_rel, rel);
                    }
                }
            }
        }
    }

    for module in modules_map.values_mut() {
        module.main_src.sort_files();
        for tree in module.test_src.values_mut() {
            tree.sort_files();
        }
        module.res.sort_files();
    }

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
        } else if rel.starts_with(&format!("{root}/")) && best.is_none_or(|b| root.len() > b.len()) {
            best = Some(root.as_str());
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

fn module_key(path: &str) -> String {
    format!("mod:{}", if path.is_empty() { "root" } else { path })
}

/// Default expanded set matching Android Studio:
/// - Module root (`app`) expanded
/// - `kotlin` / `java` / `kotlin+java` expanded, with single-child package chain auto-expanded
/// - `manifests`, `res`, and `Gradle Scripts` collapsed
pub fn default_expanded(model: &AndroidTreeModel) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for m in &model.modules {
        let mk = module_key(&m.path);
        set.insert(mk.clone());
        let src_key = format!("{mk}/src");
        set.insert(src_key.clone());
        m.main_src.expand_single_chain(&src_key, &mut set);
    }
    set
}

fn collect_compact_keys(node: &DirNode, parent_key: &str, compact: bool, out: &mut BTreeSet<String>) {
    for (name, child) in &node.dirs {
        let (_, key, target) = compact_chain(name, child, parent_key, compact);
        out.insert(key.clone());
        collect_compact_keys(target, &key, compact, out);
    }
}

/// Expand the selected folder key and all of its descendant folders (honoring `compact_packages`
/// and `flatten_packages`). Returns `true` if `selected_key` matched a known folder in the model.
pub fn expand_subtree(
    model: &AndroidTreeModel,
    selected_key: &str,
    compact_packages: bool,
    flatten_packages: bool,
    expanded: &mut BTreeSet<String>,
) -> bool {
    if selected_key == "gradle" {
        if !model.gradle_scripts.is_empty() {
            expanded.insert("gradle".to_string());
            return true;
        }
        return false;
    }

    for m in &model.modules {
        let mk = module_key(&m.path);
        if selected_key == mk {
            expanded.insert(mk.clone());
            if !m.manifests.is_empty() {
                expanded.insert(format!("{mk}/manifests"));
            }
            let src_key = format!("{mk}/src");
            if !m.main_src.is_empty() || !m.test_src.is_empty() {
                expanded.insert(src_key.clone());
                if flatten_packages {
                    let mut flat = Vec::new();
                    collect_flat_packages(&m.main_src, "", &src_key, &mut flat);
                    for (_, key, _) in flat {
                        expanded.insert(key);
                    }
                    for (source_set, tree) in &m.test_src {
                        let mut flat_test = Vec::new();
                        collect_flat_packages(tree, "", &format!("{src_key}/set:{source_set}"), &mut flat_test);
                        for (_, key, _) in flat_test {
                            expanded.insert(key);
                        }
                    }
                } else {
                    collect_compact_keys(&m.main_src, &src_key, compact_packages, expanded);
                    for (source_set, tree) in &m.test_src {
                        collect_compact_keys(tree, &format!("{src_key}/set:{source_set}"), compact_packages, expanded);
                    }
                }
            }
            if !m.res.is_empty() {
                let rk = format!("{mk}/res");
                expanded.insert(rk.clone());
                collect_compact_keys(&m.res, &rk, false, expanded);
            }
            return true;
        }

        if selected_key == format!("{mk}/manifests") {
            if !m.manifests.is_empty() {
                expanded.insert(selected_key.to_string());
                return true;
            }
            return false;
        }

        let src_key = format!("{mk}/src");
        if selected_key == src_key {
            expanded.insert(src_key.clone());
            if flatten_packages {
                let mut flat = Vec::new();
                collect_flat_packages(&m.main_src, "", &src_key, &mut flat);
                for (_, key, _) in flat {
                    expanded.insert(key);
                }
                for (source_set, tree) in &m.test_src {
                    let mut flat_test = Vec::new();
                    collect_flat_packages(tree, "", &format!("{src_key}/set:{source_set}"), &mut flat_test);
                    for (_, key, _) in flat_test {
                        expanded.insert(key);
                    }
                }
            } else {
                collect_compact_keys(&m.main_src, &src_key, compact_packages, expanded);
                for (source_set, tree) in &m.test_src {
                    collect_compact_keys(tree, &format!("{src_key}/set:{source_set}"), compact_packages, expanded);
                }
            }
            return true;
        }

        if flatten_packages {
            let mut flat = Vec::new();
            collect_flat_packages(&m.main_src, "", &src_key, &mut flat);
            if flat.iter().any(|(_, key, _)| key == selected_key) {
                expanded.insert(selected_key.to_string());
                return true;
            }
            for (source_set, tree) in &m.test_src {
                let mut flat_test = Vec::new();
                collect_flat_packages(tree, "", &format!("{src_key}/set:{source_set}"), &mut flat_test);
                if flat_test.iter().any(|(_, key, _)| key == selected_key) {
                    expanded.insert(selected_key.to_string());
                    return true;
                }
            }
        } else {
            if let Some(target) = find_dir_by_key(&m.main_src, &src_key, selected_key, compact_packages) {
                expanded.insert(selected_key.to_string());
                collect_compact_keys(target, selected_key, compact_packages, expanded);
                return true;
            }

            for (source_set, tree) in &m.test_src {
                let key_prefix = format!("{src_key}/set:{source_set}");
                if let Some(target) = find_dir_by_key(tree, &key_prefix, selected_key, compact_packages) {
                    expanded.insert(selected_key.to_string());
                    collect_compact_keys(target, selected_key, compact_packages, expanded);
                    return true;
                }
            }
        }

        let res_key = format!("{mk}/res");
        if selected_key == res_key {
            expanded.insert(res_key.clone());
            collect_compact_keys(&m.res, &res_key, false, expanded);
            return true;
        }
        if let Some(target) = find_dir_by_key(&m.res, &res_key, selected_key, false) {
            expanded.insert(selected_key.to_string());
            collect_compact_keys(target, selected_key, false, expanded);
            return true;
        }
    }

    false
}

fn find_dir_by_key<'a>(
    node: &'a DirNode,
    parent_key: &str,
    target_key: &str,
    compact: bool,
) -> Option<&'a DirNode> {
    for (name, child) in &node.dirs {
        let (_, key, target) = compact_chain(name, child, parent_key, compact);
        if key == target_key {
            return Some(target);
        }
        if let Some(found) = find_dir_by_key(target, &key, target_key, compact) {
            return Some(found);
        }
    }
    None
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

fn compact_chain<'a>(
    name: &str,
    node: &'a DirNode,
    parent_key: &str,
    compact: bool,
) -> (String, String, &'a DirNode) {
    let mut label = name.to_string();
    let mut key = format!("{parent_key}/{name}");
    let mut cur = node;
    while compact && cur.dirs.len() == 1 && cur.files.is_empty() {
        let (next_name, next_child) = cur.dirs.iter().next().unwrap();
        label.push('.');
        label.push_str(next_name);
        key = format!("{key}/{next_name}");
        cur = next_child;
    }
    (label, key, cur)
}

fn render_dir_node(
    node: &DirNode,
    parent_key: &str,
    dir_icon: &str,
    top_detail: Option<&str>,
    compact: bool,
    expanded: &BTreeSet<String>,
    items: &mut Vec<TreeRow>,
) {
    for (name, child) in &node.dirs {
        let (label, key, target) = compact_chain(name, child, parent_key, compact);
        let open = expanded.contains(&key);
        items.push(TreeRow {
            key: key.clone(),
            parent: Some(parent_key.to_string()),
            label,
            icon: Some(dir_icon.to_string()),
            detail: top_detail.map(str::to_string),
            expandable: true,
            expanded: open,
        });
        if open {
            render_dir_node(target, &key, dir_icon, None, compact, expanded, items);
        }
    }
    for (fname, rel) in &node.files {
        items.push(TreeRow {
            key: file_key(rel),
            parent: Some(parent_key.to_string()),
            label: fname.clone(),
            icon: Some(icon_for_file(rel).to_string()),
            detail: None,
            expandable: false,
            expanded: false,
        });
    }
}

/// Render the `AndroidTreeModel` into serializable rows honoring `expanded`,
/// `compact_packages` (Android Studio's Compact Middle Packages), and `flatten_packages`.
pub fn render_rows(
    model: &AndroidTreeModel,
    expanded: &BTreeSet<String>,
    compact_packages: bool,
    flatten_packages: bool,
) -> Vec<TreeRow> {
    let mut items = Vec::new();

    for m in &model.modules {
        let mod_name = if m.path.is_empty() {
            "app".to_string()
        } else {
            m.path.replace('/', ":")
        };
        let mk = module_key(&m.path);
        let mod_open = expanded.contains(&mk);
        items.push(TreeRow {
            key: mk.clone(),
            parent: None,
            label: mod_name,
            icon: Some("module".to_string()),
            detail: None,
            expandable: true,
            expanded: mod_open,
        });

        if !mod_open {
            continue;
        }

        // manifests
        if !m.manifests.is_empty() {
            let k = format!("{mk}/manifests");
            let open = expanded.contains(&k);
            items.push(TreeRow {
                key: k.clone(),
                parent: Some(mk.clone()),
                label: "manifests".to_string(),
                icon: Some("folder".to_string()),
                detail: None,
                expandable: true,
                expanded: open,
            });
            if open {
                for (label, rel) in &m.manifests {
                    items.push(TreeRow {
                        key: file_key(rel),
                        parent: Some(k.clone()),
                        label: label.clone(),
                        icon: Some(icon_for_file(rel).to_string()),
                        detail: None,
                        expandable: false,
                        expanded: false,
                    });
                }
            }
        }

        // kotlin / java / kotlin+java
        if !m.main_src.is_empty() || !m.test_src.is_empty() {
            let k = format!("{mk}/src");
            let open = expanded.contains(&k);
            items.push(TreeRow {
                key: k.clone(),
                parent: Some(mk.clone()),
                label: m.src_label().to_string(),
                icon: Some("folder-source".to_string()),
                detail: None,
                expandable: true,
                expanded: open,
            });
            if open {
                if flatten_packages {
                    let mut flat = Vec::new();
                    collect_flat_packages(&m.main_src, "", &k, &mut flat);
                    for (dot, key, node) in flat {
                        let open_pkg = expanded.contains(&key);
                        items.push(TreeRow {
                            key: key.clone(),
                            parent: Some(k.clone()),
                            label: dot,
                            icon: Some("package".to_string()),
                            detail: None,
                            expandable: true,
                            expanded: open_pkg,
                        });
                        if open_pkg {
                            for (fname, rel) in &node.files {
                                items.push(TreeRow {
                                    key: file_key(rel),
                                    parent: Some(key.clone()),
                                    label: fname.clone(),
                                    icon: Some(icon_for_file(rel).to_string()),
                                    detail: None,
                                    expandable: false,
                                    expanded: false,
                                });
                            }
                        }
                    }
                    for (fname, rel) in &m.main_src.files {
                        items.push(TreeRow {
                            key: file_key(rel),
                            parent: Some(k.clone()),
                            label: fname.clone(),
                            icon: Some(icon_for_file(rel).to_string()),
                            detail: None,
                            expandable: false,
                            expanded: false,
                        });
                    }
                    for (source_set, tree) in &m.test_src {
                        if !tree.is_empty() {
                            let detail = format!("({source_set})");
                            let key_prefix = format!("{k}/set:{source_set}");
                            let mut flat_test = Vec::new();
                            collect_flat_packages(tree, "", &key_prefix, &mut flat_test);
                            for (dot, key, node) in flat_test {
                                let open_pkg = expanded.contains(&key);
                                items.push(TreeRow {
                                    key: key.clone(),
                                    parent: Some(k.clone()),
                                    label: dot,
                                    icon: Some("folder-test".to_string()),
                                    detail: Some(detail.clone()),
                                    expandable: true,
                                    expanded: open_pkg,
                                });
                                if open_pkg {
                                    for (fname, rel) in &node.files {
                                        items.push(TreeRow {
                                            key: file_key(rel),
                                            parent: Some(key.clone()),
                                            label: fname.clone(),
                                            icon: Some(icon_for_file(rel).to_string()),
                                            detail: None,
                                            expandable: false,
                                            expanded: false,
                                        });
                                    }
                                }
                            }
                            for (fname, rel) in &tree.files {
                                items.push(TreeRow {
                                    key: file_key(rel),
                                    parent: Some(k.clone()),
                                    label: fname.clone(),
                                    icon: Some(icon_for_file(rel).to_string()),
                                    detail: Some(detail.clone()),
                                    expandable: false,
                                    expanded: false,
                                });
                            }
                        }
                    }
                } else {
                    render_dir_node(&m.main_src, &k, "package", None, compact_packages, expanded, &mut items);
                    for (source_set, tree) in &m.test_src {
                        if !tree.is_empty() {
                            let detail = format!("({source_set})");
                            let key_prefix = format!("{k}/set:{source_set}");
                            for (name, child) in &tree.dirs {
                                let (label, key, target) = compact_chain(name, child, &key_prefix, compact_packages);
                                let child_open = expanded.contains(&key);
                                items.push(TreeRow {
                                    key: key.clone(),
                                    parent: Some(k.clone()),
                                    label,
                                    icon: Some("folder-test".to_string()),
                                    detail: Some(detail.clone()),
                                    expandable: true,
                                    expanded: child_open,
                                });
                                if child_open {
                                    render_dir_node(target, &key, "package", None, compact_packages, expanded, &mut items);
                                }
                            }
                            for (fname, rel) in &tree.files {
                                items.push(TreeRow {
                                    key: file_key(rel),
                                    parent: Some(k.clone()),
                                    label: fname.clone(),
                                    icon: Some(icon_for_file(rel).to_string()),
                                    detail: Some(detail.clone()),
                                    expandable: false,
                                    expanded: false,
                                });
                            }
                        }
                    }
                }
            }
        }

        // res
        if !m.res.is_empty() {
            let k = format!("{mk}/res");
            let open = expanded.contains(&k);
            items.push(TreeRow {
                key: k.clone(),
                parent: Some(mk.clone()),
                label: "res".to_string(),
                icon: Some("folder-resources".to_string()),
                detail: None,
                expandable: true,
                expanded: open,
            });
            if open {
                render_dir_node(&m.res, &k, "folder", None, false, expanded, &mut items);
            }
        }
    }

    // Gradle Scripts
    if !model.gradle_scripts.is_empty() {
        let gk = "gradle";
        let open = expanded.contains(gk);
        items.push(TreeRow {
            key: gk.to_string(),
            parent: None,
            label: "Gradle Scripts".to_string(),
            icon: Some("file-gradle".to_string()),
            detail: None,
            expandable: true,
            expanded: open,
        });
        if open {
            for (label, detail, rel) in &model.gradle_scripts {
                items.push(TreeRow {
                    key: file_key(rel),
                    parent: Some(gk.to_string()),
                    label: label.clone(),
                    icon: Some(icon_for_file(rel).to_string()),
                    detail: Some(detail.clone()),
                    expandable: false,
                    expanded: false,
                });
            }
        }
    }

    items
}

/// Render the `AndroidTreeModel` into a flat list of `TreeItem`s honoring `expanded`
/// and `compact_packages` (Android Studio's Compact Middle Packages).
#[cfg(test)]
pub fn render_tree(model: &AndroidTreeModel, expanded: &BTreeSet<String>, compact_packages: bool) -> Vec<TreeItem> {
    render_rows(model, expanded, compact_packages, false).into_iter().map(Into::into).collect()
}
