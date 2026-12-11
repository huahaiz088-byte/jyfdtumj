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

use lazy_static::lazy_static;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;

lazy_static! {
    static ref PROJECT_NAME_REGEX: Regex = Regex::new(r"^[a-zA-Z0-9_-]{1,64}$").unwrap();
}
use thiserror::Error;

use crate::storage::file::FileStorage;

#[derive(Error, Debug)]
pub enum MetaError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    Parse(String),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VersionMeta {
    pub version: String,
    pub build_id: String,
    pub uploads: Vec<UploadRecord>,
    pub active: bool,
    #[serde(default)]
    pub upload_time: i64,
    #[serde(default)]
    pub upload_time_rfc3339: String,
    #[serde(default)]
    pub file_hash: String,
    #[serde(default)]
    pub file_path: String,
    #[serde(default)]
    pub dialog: String,
    #[serde(default)]
    pub msg: String,
    #[serde(default)]
    pub force: bool,
    #[serde(default)]
    pub timeout: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UploadRecord {
    pub timestamp: String,
    pub file_hash: String,
    pub file_path: String,
    pub size: u64,
    pub uploader: String,
    #[serde(default)]
    pub notes: String,
}

pub struct MetaStorage;

impl MetaStorage {
    /// 加载所有版本的元数据
    pub fn load_all_versions(
        project: &str,
        base_dir: &Path,
    ) -> Result<Vec<VersionMeta>, MetaError> {
        let meta_path = base_dir.join(project).join("versions").join("version.json");
        if !meta_path.exists() {
            return Ok(Vec::new());
        }

        let content = FileStorage::read_file(&meta_path)?;
        serde_json::from_slice(&content).map_err(|e| MetaError::Parse(e.to_string()))
    }
}

impl VersionMeta {
    /// 查找指定版本
    pub fn find_version(
        project: &str,
        version: &str,
        base_dir: &Path,
    ) -> Result<Option<Self>, MetaError> {
        let all_meta = MetaStorage::load_all_versions(project, base_dir)?;
        Ok(all_meta.into_iter().find(|m| m.version == version))
    }

    /// 验证版本号格式
    pub fn validate_version_format(version: &str) -> bool {
        version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.')
    }
}
