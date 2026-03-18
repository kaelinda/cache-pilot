use super::{RuleDef, RuleGroupDef, SceneRules};

pub struct IosRules;

impl SceneRules for IosRules {
    fn get_rule_groups(&self) -> Vec<RuleGroupDef> {
        vec![
            RuleGroupDef {
                id: "xcode_caches".into(),
                name: "Xcode 缓存".into(),
                icon: "Hammer".into(),
                description: "Xcode 构建缓存和派生数据".into(),
                rules: vec![
                    RuleDef {
                        id: "xcode_derived_data".into(),
                        name: "DerivedData".into(),
                        description: "Xcode 构建产物和索引数据".into(),
                        paths: vec!["~/Library/Developer/Xcode/DerivedData".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "xcode_archives".into(),
                        name: "Archives".into(),
                        description: "Xcode 归档文件 (旧版本 App 归档)".into(),
                        paths: vec!["~/Library/Developer/Xcode/Archives".into()],
                        safety_level: "balanced".into(),
                    },
                    RuleDef {
                        id: "xcode_caches".into(),
                        name: "Xcode Caches".into(),
                        description: "Xcode 内部缓存文件".into(),
                        paths: vec!["~/Library/Caches/com.apple.dt.Xcode".into()],
                        safety_level: "safe".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "simulators".into(),
                name: "iOS 模拟器".into(),
                icon: "Smartphone".into(),
                description: "iOS 模拟器数据和运行时".into(),
                rules: vec![
                    RuleDef {
                        id: "sim_devices".into(),
                        name: "模拟器设备数据".into(),
                        description: "模拟器安装的 App 数据和缓存".into(),
                        paths: vec!["~/Library/Developer/CoreSimulator/Devices".into()],
                        safety_level: "balanced".into(),
                    },
                    RuleDef {
                        id: "sim_caches".into(),
                        name: "模拟器缓存".into(),
                        description: "模拟器运行时缓存文件".into(),
                        paths: vec!["~/Library/Developer/CoreSimulator/Caches".into()],
                        safety_level: "safe".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "package_managers".into(),
                name: "依赖管理".into(),
                icon: "Package".into(),
                description: "CocoaPods、Carthage、SPM 缓存".into(),
                rules: vec![
                    RuleDef {
                        id: "cocoapods_cache".into(),
                        name: "CocoaPods 缓存".into(),
                        description: "CocoaPods 下载的 Pod 缓存".into(),
                        paths: vec!["~/Library/Caches/CocoaPods".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "carthage_cache".into(),
                        name: "Carthage 构建缓存".into(),
                        description: "Carthage 编译的框架缓存".into(),
                        paths: vec!["~/Library/Caches/org.carthage.CarthageKit".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "spm_cache".into(),
                        name: "SPM 缓存".into(),
                        description: "Swift Package Manager 缓存".into(),
                        paths: vec!["~/Library/Caches/org.swift.swiftpm".into()],
                        safety_level: "safe".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "device_support".into(),
                name: "真机支持".into(),
                icon: "Cable".into(),
                description: "iOS 设备调试符号和支持文件".into(),
                rules: vec![
                    RuleDef {
                        id: "ios_device_support".into(),
                        name: "iOS DeviceSupport".into(),
                        description: "iOS 真机调试符号文件".into(),
                        paths: vec!["~/Library/Developer/Xcode/iOS DeviceSupport".into()],
                        safety_level: "balanced".into(),
                    },
                    RuleDef {
                        id: "watchos_device_support".into(),
                        name: "watchOS DeviceSupport".into(),
                        description: "watchOS 真机调试符号文件".into(),
                        paths: vec!["~/Library/Developer/Xcode/watchOS DeviceSupport".into()],
                        safety_level: "balanced".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "logs".into(),
                name: "日志文件".into(),
                icon: "FileText".into(),
                description: "Xcode 和模拟器产生的日志文件".into(),
                rules: vec![
                    RuleDef {
                        id: "xcode_logs".into(),
                        name: "Xcode 日志".into(),
                        description: "Xcode 构建和调试日志".into(),
                        paths: vec!["~/Library/Developer/Xcode/UserData/IB Support".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "instruments_data".into(),
                        name: "Instruments 数据".into(),
                        description: "性能分析工具产生的 trace 文件".into(),
                        paths: vec!["~/Library/Developer/Xcode/UserData/Instruments".into()],
                        safety_level: "balanced".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "build_artifacts".into(),
                name: "构建产物".into(),
                icon: "Box".into(),
                description: "编译中间产物和旧版产物".into(),
                rules: vec![
                    RuleDef {
                        id: "module_cache".into(),
                        name: "模块缓存".into(),
                        description: "Clang/Swift 模块编译缓存".into(),
                        paths: vec![
                            "~/Library/Developer/Xcode/DerivedData/ModuleCache.noindex".into(),
                        ],
                        safety_level: "safe".into(),
                    },
                ],
            },
            RuleGroupDef {
                id: "large_assets".into(),
                name: "大型资源".into(),
                icon: "FileArchive".into(),
                description: "Xcode 文档和旧版 SDK 等大型文件".into(),
                rules: vec![
                    RuleDef {
                        id: "xcode_docsets".into(),
                        name: "文档集".into(),
                        description: "Xcode 离线文档缓存".into(),
                        paths: vec!["~/Library/Developer/Shared/Documentation/DocSets".into()],
                        safety_level: "safe".into(),
                    },
                    RuleDef {
                        id: "old_sdks".into(),
                        name: "旧版 SDK".into(),
                        description: "不再使用的旧版 iOS SDK".into(),
                        paths: vec!["~/Library/Developer/Platforms".into()],
                        safety_level: "deep".into(),
                    },
                ],
            },
        ]
    }
}
