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

use crate::storage::file::FileStorage;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProjectConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Deserialization error: {0}")]
    Deserialize(#[from] serde_json::Error),
}

impl ProjectConfig {
    pub const MAX_VERSIONS: usize = 30;

    pub fn load(project: &str, base_dir: &Path) -> Result<Self, ProjectConfigError> {
        let path = base_dir.join(project).with_extension("json");

        match FileStorage::read_file(&path) {
            Ok(content) => Ok(serde_json::from_slice(&content)?),
            Err(e) => Err(e.into()),
        }
    }

    pub fn exists(project: &str, base_dir: &Path) -> Result<bool, ProjectConfigError> {
        let path = base_dir.join(project).with_extension("json");
        Ok(path.exists())
    }

    pub fn save(&self, projects_dir: &Path) -> Result<(), ProjectConfigError> {
        let path = projects_dir.join(&self.name).with_extension("json");
        let content = serde_json::to_vec_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn get_active_version(
        project: &str,
        base_dir: &Path,
    ) -> Result<Option<String>, ProjectConfigError> {
        let config = Self::load(project, base_dir)?;
        if config.current_version.is_empty() {
            Ok(None)
        } else {
            Ok(Some(config.current_version))
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub first_upload_time: String,
    pub settings: ProjectSettings,
    #[serde(default)]
    pub current_version: String,
    #[serde(default)]
    pub versions: Vec<crate::storage::meta::version::VersionMeta>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ProjectSettings {
    #[serde(default)]
    pub min_version: String,
    #[serde(default)]
    pub timeout: u64,
    #[serde(default = "default_strict_version")]
    pub strict_version: bool,
    #[serde(default)]
    pub project_type: ProjectType,
}

/// 项目类型枚举
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectType {
    Android,
    Ios,
}

impl Default for ProjectType {
    fn default() -> Self {
        ProjectType::Android
    }
}

fn default_enabled() -> bool {
    true
}
fn default_strict_version() -> bool {
    true
}
