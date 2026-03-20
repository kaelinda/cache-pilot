use super::{RuleDef, RuleGroupDef, SceneRules};

pub struct GeneralBasicRules;

impl SceneRules for GeneralBasicRules {
    fn get_rule_groups(&self) -> Vec<RuleGroupDef> {
        vec![
            RuleGroupDef {
                id: "trash".into(),
                name: "废纸篓".into(),
                icon: "Trash2".into(),
                description: "Finder 废纸篓中已删除的文件".into(),
                rules: vec![RuleDef {
                    id: "finder_trash".into(),
                    name: "Finder 废纸篓".into(),
                    description: "用户删除的文件和文件夹".into(),
                    paths: vec!["~/.Trash".into()],
                    safety_level: "safe".into(),
                }],
            },
            RuleGroupDef {
                id: "browser_caches".into(),
                name: "浏览器缓存".into(),
                icon: "Globe".into(),
                description: "Chrome、Safari 等浏览器产生的缓存数据".into(),
                rules: vec![
                    RuleDef {
                        id: "chrome_cache".into(),
                        name: "Chrome 缓存".into(),
                        description: "网页资源与媒体缓存".into(),
                        paths: vec!["~/Library/Caches/Google/Chrome".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "chrome_cookies".into(),
                        name: "Chrome Cookie".into(),
                        description: "网站登录与偏好数据".into(),
                        paths: vec![
                            "~/Library/Application Support/Google/Chrome/Default/Cookies".into(),
                        ],
                        safety_level: "balanced".into(),
                    },
                    RuleDef {
                        id: "safari_cache".into(),
                        name: "Safari 缓存".into(),
                        description: "Safari 浏览器网页缓存".into(),
                        paths: vec!["~/Library/Caches/com.apple.Safari".into()],
                        safety_level: "safe".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "mail_caches".into(),
                name: "邮件缓存".into(),
                icon: "Mail".into(),
                description: "Apple Mail 应用的缓存和附件下载".into(),
                rules: vec![
                    RuleDef {
                        id: "mail_cache".into(),
                        name: "Mail 缓存".into(),
                        description: "邮件应用缓存数据".into(),
                        paths: vec!["~/Library/Caches/com.apple.mail".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "mail_downloads".into(),
                        name: "Mail 下载附件".into(),
                        description: "邮件中预览和下载的附件文件".into(),
                        paths: vec![
                            "~/Library/Containers/com.apple.mail/Data/Library/Mail Downloads"
                                .into(),
                        ],
                        safety_level: "balanced".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "system_logs".into(),
                name: "系统日志".into(),
                icon: "FileText".into(),
                description: "系统和应用产生的日志与诊断报告".into(),
                rules: vec![
                    RuleDef {
                        id: "user_logs".into(),
                        name: "用户日志".into(),
                        description: "应用运行日志文件".into(),
                        paths: vec!["~/Library/Logs".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "diagnostic_reports".into(),
                        name: "系统诊断报告".into(),
                        description: "崩溃报告和系统诊断数据".into(),
                        paths: vec!["~/Library/Logs/DiagnosticReports".into()],
                        safety_level: "safe".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "downloads".into(),
                name: "下载文件".into(),
                icon: "Download".into(),
                description: "Downloads 文件夹中的所有文件".into(),
                rules: vec![RuleDef {
                    id: "downloads_folder".into(),
                    name: "Downloads 文件夹".into(),
                    description: "浏览器和应用下载的文件".into(),
                    paths: vec!["~/Downloads".into()],
                    safety_level: "deep".into(),
                }],
            },
        ]
    }
}
