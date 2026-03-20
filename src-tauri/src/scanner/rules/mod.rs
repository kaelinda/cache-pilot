pub mod ios;
pub mod general_basic;
pub mod general_dev;
pub mod general_large;

use crate::models::{RuleGroup, ScanRule};
use std::path::Path;

pub trait SceneRules {
    fn get_rule_groups(&self) -> Vec<RuleGroupDef>;
}

pub struct RuleGroupDef {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub rules: Vec<RuleDef>,
}

pub struct RuleDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub paths: Vec<String>,
    pub safety_level: String,
}

pub fn get_scene_rules(scene: &str) -> Box<dyn SceneRules> {
    match scene {
        "ios" => Box::new(ios::IosRules),
        "general_basic" => Box::new(general_basic::GeneralBasicRules),
        "general_large" => Box::new(general_large::GeneralLargeRules),
        "general_dev" => Box::new(general_dev::GeneralDevRules),
        _ => Box::new(ios::IosRules),
    }
}

/// Calculate directory size
pub fn dir_size(path: &Path) -> (u64, u64) {
    let mut total_size: u64 = 0;
    let mut file_count: u64 = 0;

    if !path.exists() {
        return (0, 0);
    }

    if path.is_file() {
        let size = path.metadata().map(|m| m.len()).unwrap_or(0);
        return (size, 1);
    }

    for entry in walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            total_size += entry.metadata().map(|m| m.len()).unwrap_or(0);
            file_count += 1;
        }
    }

    (total_size, file_count)
}

pub fn expand_path(path_template: &str) -> String {
    let home = dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    path_template.replace("~", &home)
}

pub fn scan_rule_def(rule_def: &RuleDef) -> Option<ScanRule> {
    let mut total_size: u64 = 0;
    let mut total_files: u64 = 0;
    let mut first_path = String::new();

    for path_template in &rule_def.paths {
        let path_str = expand_path(path_template);
        let path = Path::new(&path_str);
        if path.exists() {
            let (size, count) = dir_size(path);
            total_size += size;
            total_files += count;
            if first_path.is_empty() {
                first_path = path_str;
            }
        }
    }

    if total_size == 0 {
        return None;
    }

    Some(ScanRule {
        id: rule_def.id.clone(),
        name: rule_def.name.clone(),
        description: rule_def.description.clone(),
        path: first_path,
        size: total_size,
        file_count: total_files,
        safety_level: rule_def.safety_level.clone(),
        checked: rule_def.safety_level == "safe",
    })
}

pub fn scan_group_def(group_def: &RuleGroupDef) -> Option<RuleGroup> {
    let rules: Vec<ScanRule> = group_def
        .rules
        .iter()
        .filter_map(|r| scan_rule_def(r))
        .collect();

    if rules.is_empty() {
        return None;
    }

    let total_size = rules.iter().map(|r| r.size).sum();
    let total_files = rules.iter().map(|r| r.file_count).sum();

    Some(RuleGroup {
        id: group_def.id.clone(),
        name: group_def.name.clone(),
        icon: group_def.icon.clone(),
        description: group_def.description.clone(),
        rules,
        total_size,
        total_files,
    })
}
