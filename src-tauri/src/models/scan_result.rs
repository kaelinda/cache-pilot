use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubDir {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub file_count: u64,
    pub modified_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub size: u64,
    pub file_count: u64,
    pub safety_level: String,
    pub checked: bool,
    pub subdir_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleGroup {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub rules: Vec<ScanRule>,
    pub total_size: u64,
    pub total_files: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub phase: String,
    pub current_path: String,
    pub scanned_items: u64,
    pub total_size: u64,
    pub progress: f64,
    pub groups_found: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub groups: Vec<RuleGroup>,
    pub total_size: u64,
    pub total_files: u64,
    pub scan_duration: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanProgress {
    pub current_file: String,
    pub cleaned_files: u64,
    pub total_files: u64,
    pub cleaned_size: u64,
    pub total_size: u64,
    pub progress: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub cleaned_size: u64,
    pub cleaned_files: u64,
    pub failed_files: u64,
    pub duration: u64,
    pub errors: Vec<String>,
}
