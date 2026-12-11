/*!
 * EasyClick 项目热更新系统 - 服务器端 [RUST重构优化版]
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 主程序入口 - 负责初始化并启动HTTP服务
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Clone)]
pub enum UpdateScenario {
    RequestUpdate, // 请求更新场景
    UploadUpdate,  // 上传更新场景
}

#[derive(Debug, Serialize, PartialEq, Clone)]
pub enum VersionChange {
    Upgrade,
    Downgrade,
    Same,
    Invalid,
}

/// 判断版本号格式
fn is_integer_version(version: &str) -> bool {
    version.chars().all(|c| c.is_ascii_digit())
}

/// 比较整数版本号
fn compare_integer_versions(v1: &str, v2: &str) -> std::cmp::Ordering {
    match (v1.parse::<u64>(), v2.parse::<u64>()) {
        (Ok(n1), Ok(n2)) => n1.cmp(&n2),
        _ => std::cmp::Ordering::Equal,
    }
}

pub fn compare_versions(version1: &str, version2: &str, scenario: UpdateScenario) -> VersionChange {
    // 检查版本号格式
    let v1_is_integer = is_integer_version(version1);
    let v2_is_integer = is_integer_version(version2);
    
    // 如果两个版本号格式不同，视为无效
    if v1_is_integer != v2_is_integer {
        return VersionChange::Invalid;
    }
    
    // 根据版本号格式选择比较方式
    if v1_is_integer && v2_is_integer {
        // 整数版本比较（iOS）
        match compare_integer_versions(version1, version2) {
            std::cmp::Ordering::Equal => VersionChange::Same,
            std::cmp::Ordering::Less => match scenario {
                UpdateScenario::RequestUpdate => VersionChange::Upgrade,
                UpdateScenario::UploadUpdate => VersionChange::Downgrade,
            },
            std::cmp::Ordering::Greater => match scenario {
                UpdateScenario::RequestUpdate => VersionChange::Downgrade,
                UpdateScenario::UploadUpdate => VersionChange::Upgrade,
            },
        }
    } else {
        // 三段式版本比较（Android）
        use semver::Version;
        match (Version::parse(version1), Version::parse(version2)) {
            (Ok(v1), Ok(v2)) => {
                match scenario {
                    UpdateScenario::RequestUpdate => {
                        if v1 == v2 {
                            VersionChange::Same
                        } else if v1 < v2 {
                            VersionChange::Upgrade
                        } else {
                            VersionChange::Downgrade
                        }
                    }
                    UpdateScenario::UploadUpdate => {
                        if v1 > v2 {
                            VersionChange::Upgrade
                        } else if v1 < v2 {
                            VersionChange::Downgrade
                        } else {
                            VersionChange::Same
                        }
                    }
                }
            }
            _ => VersionChange::Invalid,
        }
    }
}
