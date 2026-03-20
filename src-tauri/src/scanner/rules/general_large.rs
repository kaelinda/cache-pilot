use super::{RuleDef, RuleGroupDef, SceneRules};
use std::path::Path;

const SIZE_THRESHOLD: u64 = 100 * 1024 * 1024; // 100 MB
const MAX_DEPTH: usize = 5;

const VIDEO_EXTS: &[&str] = &["mp4", "mov", "avi", "mkv", "wmv", "flv", "webm", "m4v"];
const ARCHIVE_EXTS: &[&str] = &["zip", "tar", "gz", "rar", "7z", "dmg", "iso", "pkg", "bz2", "xz"];

pub struct GeneralLargeRules;

impl SceneRules for GeneralLargeRules {
    fn get_rule_groups(&self) -> Vec<RuleGroupDef> {
        let home = match dirs::home_dir() {
            Some(h) => h,
            None => return vec![],
        };

        let mut videos: Vec<RuleDef> = Vec::new();
        let mut archives: Vec<RuleDef> = Vec::new();
        let mut others: Vec<RuleDef> = Vec::new();

        for entry in walkdir::WalkDir::new(&home)
            .max_depth(MAX_DEPTH)
            .into_iter()
            .filter_entry(|e| should_visit(e, &home))
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if size < SIZE_THRESHOLD {
                continue;
            }

            let path = entry.path();
            let path_str = path.to_string_lossy().to_string();
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();

            let size_label = format_size(size);
            let rule = RuleDef {
                id: format!("large_{}", uuid::Uuid::new_v4().to_string().replace('-', "")[..8].to_string()),
                name: file_name,
                description: format!("{} · {}", size_label, path_str),
                paths: vec![path_str],
                safety_level: "balanced".into(),
            };

            if VIDEO_EXTS.contains(&ext.as_str()) {
                videos.push(rule);
            } else if ARCHIVE_EXTS.contains(&ext.as_str()) {
                archives.push(rule);
            } else {
                others.push(rule);
            }
        }

        // 按大小降序排列
        videos.sort_by(|a, b| b.paths[0].cmp(&a.paths[0]));
        archives.sort_by(|a, b| b.paths[0].cmp(&a.paths[0]));
        others.sort_by(|a, b| b.paths[0].cmp(&a.paths[0]));

        let mut groups = Vec::new();

        if !videos.is_empty() {
            groups.push(RuleGroupDef {
                id: "large_videos".into(),
                name: "视频文件".into(),
                icon: "Film".into(),
                description: "大于 100MB 的视频文件".into(),
                rules: videos,
            });
        }

        if !archives.is_empty() {
            groups.push(RuleGroupDef {
                id: "large_archives".into(),
                name: "压缩包 / 磁盘镜像".into(),
                icon: "FileArchive".into(),
                description: "大于 100MB 的压缩包和磁盘镜像".into(),
                rules: archives,
            });
        }

        if !others.is_empty() {
            groups.push(RuleGroupDef {
                id: "large_others".into(),
                name: "其他大文件".into(),
                icon: "File".into(),
                description: "大于 100MB 的其他类型文件".into(),
                rules: others,
            });
        }

        groups
    }
}

/// 判断目录是否应该被遍历
fn should_visit(entry: &walkdir::DirEntry, home: &Path) -> bool {
    let path = entry.path();

    // 允许 home 目录本身
    if path == home {
        return true;
    }

    // 跳过隐藏文件/目录（以 . 开头）
    if let Some(name) = path.file_name() {
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') {
            return false;
        }
    }

    // 对于 home 的直接子目录，跳过 Library
    if path.parent() == Some(home) {
        if let Some(name) = path.file_name() {
            let name_str = name.to_string_lossy();
            if name_str == "Library" {
                return false;
            }
        }
    }

    true
}

fn format_size(bytes: u64) -> String {
    const GB: u64 = 1024 * 1024 * 1024;
    const MB: u64 = 1024 * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else {
        format!("{:.0} MB", bytes as f64 / MB as f64)
    }
}
