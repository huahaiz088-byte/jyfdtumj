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


use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use std::fs::{self, File};
use std::io::Result;
use std::collections::HashMap;
use filelock::FileLock;

#[derive(Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    pub first_upload_time: String,
    pub settings: ProjectSettings,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectSettings {
    pub min_version: String,
    pub timeout: u64,
    #[serde(default = "default_strict_version")]
    pub strict_version: bool   // 是否启用严格版本检查
}

fn default_strict_version() -> bool { true }



#[derive(Serialize, Deserialize, Clone)]
pub struct VersionMeta {
    pub version: String,          // 主版本号 (如1.0.0)
    pub build_id: String,          // 唯一构建ID (时间戳+随机数)
    pub uploads: Vec<UploadRecord>, // 同版本上传记录
    pub active: bool,              // 是否启用版本
    pub dialog: bool,              // 是否显示对话框
    pub force: bool                // 是否强制更新
}

#[derive(Serialize, Deserialize, Clone)]
pub struct UploadRecord {
    pub timestamp: String,        // 上传时间 (ISO 8601)
    pub file_hash: String,        // 文件哈希 (SHA256)
    pub file_path: String,        // 文件存储路径
    pub size: u64,                // 文件大小(字节)
    pub uploader: String,         // 上传者标识
    #[serde(default)]
    pub notes: String             // 构建备注
}

pub struct MetaStorage;

impl MetaStorage {
    /// 检查版本是否存在（不区分大小写）
    pub fn version_exists(project: &str, version: &str, base_dir: &Path) -> Result<bool> {
        let versions = Self::load_all_versions(project, base_dir)?;
        Ok(versions.iter()
            .any(|v| v.version.eq_ignore_ascii_case(version)))
    }

    /// 保存项目元数据
    pub fn save_project_meta(
        project: &str,
        meta: &ProjectConfig,
        base_dir: &Path
    ) -> Result<()> {
        let path = Self::get_project_meta_path(project, base_dir);
        let content = serde_json::to_string_pretty(meta)?;
        fs::write(&path, content)?;
        Ok(())
    }

    /// 保存版本元数据
    pub fn save_version_meta(
        project: &str,
        meta: &VersionMeta,
        base_dir: &Path
    ) -> Result<()> {
        let path = Self::get_version_meta_path(project, base_dir);
        let mut versions = Self::load_all_versions(project, base_dir)?;
        
        if let Some(index) = versions.iter().position(|v| v.version == meta.version) {
            versions[index] = meta.clone();
        } else {
            versions.push(meta.clone());
        }
        
        let content = serde_json::to_string_pretty(&versions)?;
        fs::write(&path, content)?;
        Ok(())
    }

    /// 获取活跃版本
    pub fn get_active_version(
        project: &str,
        base_dir: &Path
    ) -> Result<Option<VersionMeta>> {
        let versions = Self::load_all_versions(project, base_dir)?;
        Ok(versions.into_iter().find(|v| v.active))
    }

    /// 更新版本状态
    pub fn update_version_status(
        project: &str,
        version: &str,
        active: bool,
        base_dir: &Path
    ) -> Result<()> {
        let path = Self::get_version_meta_path(project, base_dir);
        let lock = Self::acquire_meta_lock(&path)?;
        
        let mut versions = Self::load_all_versions(project, base_dir)?;
        if let Some(v) = versions.iter_mut().find(|v| v.version == version) {
            v.active = active;
        }
        
        let content = serde_json::to_string_pretty(&versions)?;
        fs::write(&path, content)?;
        
        lock.release()?;
        Ok(())
    }

    fn load_all_versions(project: &str, base_dir: &Path) -> Result<Vec<VersionMeta>> {
        let path = Self::get_version_meta_path(project, base_dir);
        if !path.exists() {
            return Ok(Vec::new());
        }
        
        let content = fs::read_to_string(&path)?;
        serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    fn get_project_meta_path(project: &str, base_dir: &Path) -> PathBuf {
        base_dir.join(project).join("project.json")
    }

    fn get_version_meta_path(project: &str, base_dir: &Path) -> PathBuf {
        base_dir.join(project).join("versions.json")
    }

    #[allow(dead_code)]
    fn acquire_meta_lock(path: &Path) -> Result<FileLock> {
        let lock_path = path.with_extension("lock");
        FileLock::lock(lock_path, true, 3000)
    }
}

fn default_enabled() -> bool { true }