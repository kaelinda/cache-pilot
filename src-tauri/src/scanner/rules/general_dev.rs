use super::{ios, RuleGroupDef, SceneRules};

pub struct GeneralDevRules;

impl SceneRules for GeneralDevRules {
    fn get_rule_groups(&self) -> Vec<RuleGroupDef> {
        let mut groups = Vec::new();
        // 聚合所有开发场景规则
        groups.extend(ios::IosRules.get_rule_groups());
        // TODO: 后续扩展
        // groups.extend(android::AndroidRules.get_rule_groups());
        // groups.extend(web::WebRules.get_rule_groups());
        groups
    }
}
