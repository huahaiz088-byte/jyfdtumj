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

use super::error::VersionError;
use crate::storage::{
    file::FileStorage,
    meta::{MetaStorage, ProjectConfig, VersionMeta},
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Default)]
pub struct LoadStats {
    pub total: usize,
    pub enabled: usize,
    pub loaded: usize,
    pub disabled: usize,
    pub failed: usize,
}

pub struct VersionManager {
    project: String,
    base_dir: PathBuf,
    lock: Arc<Mutex<()>>,
}

impl VersionManager {
    /// 切换并激活指定版本
    ///
    /// 工作流程：
    /// 1. 停用当前版本（如存在）
    /// 2. 激活目标版本
    /// 3. 记录操作日志
    ///
    /// 调用层级：
    /// 本方法 → MetaStorage → VersionFileStorage
    pub fn switch_version(&self, version: &str) -> Result<(), VersionError> {
        // 加载项目主配置
        let mut config = ProjectConfig::load(&self.project, &self.base_dir)?;

        // 验证目标版本存在
        if !config.versions.iter().any(|v| v.version == version) {
            return Err(VersionError::NotFound(version.to_string()));
        }

        // 更新所有版本状态（直接修改主配置）
        for v in &mut config.versions {
            v.active = v.version == version;
        }

        // 保存更新后的主配置
        let config_path = self.base_dir.join(&self.project).with_extension("json");
        let content = serde_json::to_string_pretty(&config)
            .map_err(|e| VersionError::Io(format!("序列化配置失败: {}", e)))?;
        FileStorage::save_file(&config_path, content.as_bytes())
            .map_err(|e| VersionError::Io(format!("写入配置文件失败: {}", e)))?;

        Ok(())
    }

    /// 回滚到上一个版本 (已注释备用)
    #[allow(dead_code)]
    pub fn rollback_version(&self, _version: &str) -> Result<String, VersionError> {
        /*
        let _lock = self.lock.lock().map_err(|e| VersionError::Io(e.to_string()))?;

        // 加载所有版本并验证目标版本存在
        let versions = MetaStorage::load_all_versions(&self.project, &self.base_dir)?;
        if !versions.iter().any(|v| v.version == version) {
            return Err(VersionError::NotFound(format!("版本 {} 不存在", version)));
        }

        // 查找当前激活版本
        let active_index = versions.iter()
            .position(|v| v.active)
            .ok_or_else(|| {
                // 项目没有激活版本
                VersionError::NotFound("没有激活版本".to_string())
            })?;

        // 检查是否可以回滚
        if active_index == 0 {
            // 项目没有可回滚的旧版本
            return Err(VersionError::RollbackFailed("没有可回滚的旧版本".to_string()));
        }

        let prev_version = &versions[active_index - 1].version;
        let current_version = versions[active_index].version.clone();

        // 验证目标版本文件存在
        let prev_meta = versions.iter()
            .find(|v| v.version == *prev_version)
            .ok_or_else(|| {
                // 找不到版本的元数据
                VersionError::NotFound(format!("版本 {} 的元数据不存在", prev_version))
            })?;

        if !self.base_dir.join(&prev_meta.file_path).exists() {
            // 版本文件不存在
            return Err(VersionError::NotFound(format!("版本 {} 的文件不存在", prev_version)));
        }

        // 执行版本切换
        // 尝试版本回滚
        let result = self.switch_version(prev_version);

        // 记录操作日志
        self.log_operation(
            "rollback",
            Some(&current_version),
            prev_version,
            result.is_ok()
        )?;

        match result {
            Ok(_) => {
                // 版本回滚成功
                Ok(prev_version.clone())
            }
            Err(e) => {
                // 版本回滚失败
                Err(e)
            }
        }
        */
        Err(VersionError::RollbackFailed("回滚功能已禁用".to_string()))
    }

    pub fn new(project: &str, base_dir: &Path) -> Self {
        Self {
            project: project.to_string(),
            base_dir: base_dir.to_path_buf(),
            lock: Arc::new(Mutex::new(())),
        }
    }

    fn log_operation(
        &self,
        _op: &str,
        _from: Option<&str>,
        _to: &str,
        _success: bool,
    ) -> Result<(), VersionError> {
        // 日志功能暂时禁用 (保留实现)
        // let log = VersionLog {
        //     timestamp: Utc::now().to_rfc3339(),
        //     operation: op.to_string(),
        //     user: std::env::var("USER").ok(),
        //     from_version: from.map(|s| s.to_string()),
        //     to_version: to.to_string(),
        //     success,
        // };
        //
        // let log_path = self.base_dir.join("version_logs.json");
        // FileStorage::append_json(&log_path, &log)
        //     .map_err(|e| VersionError::Io(format!("Failed to write log: {}", e)))
        Ok(())
    }

    pub fn get_active(&self) -> Result<VersionMeta, VersionError> {
        // 记录调试信息
        log::debug!("开始获取项目 {} 的激活版本", self.project);

        let config = ProjectConfig::load(&self.project, &self.base_dir).map_err(|e| {
            log::error!("加载项目 {} 配置失败: {}", self.project, e);
            e
        })?;

        // 检查项目是否启用
        if !config.enabled {
            log::warn!("项目 {} 已禁用", self.project);
            return Err(VersionError::ProjectDisabled);
        }

        // 记录所有版本信息
        log::debug!(
            "项目 {} 的版本列表: {:?}",
            self.project,
            config
                .versions
                .iter()
                .map(|v| &v.version)
                .collect::<Vec<_>>()
        );

        // 严格使用 active 标记查找激活版本
        let active_version = config
            .versions
            .iter()
            .find(|v| v.active)
            .cloned()
            .ok_or_else(|| {
                let err = VersionError::NotFound(format!(
                    "项目 {} 没有激活的版本 (检查 versions 数组中的 active 标记)",
                    self.project
                ));
                log::error!("{}", err);
                err
            })?;

        log::info!(
            "找到项目 {} 的激活版本: {}",
            self.project,
            active_version.version
        );

        // 处理文件路径
        let file_path = {
            // 移除Windows长路径前缀
            let normalized_path = active_version
                .file_path
                .trim_start_matches(r"\\?\")
                .trim_start_matches(r"\??\");

            // 处理相对路径（如果配置中使用的是相对路径）
            if normalized_path.starts_with(&self.project) {
                // 已经是相对于项目目录的路径
                self.base_dir.join(normalized_path)
            } else {
                // 假设是相对于项目子目录的路径
                self.base_dir.join(&self.project).join(normalized_path)
            }
        };

        log::debug!("解析后的文件路径: {}", file_path.display());

        if !file_path.exists() {
            let err = VersionError::NotFound(format!(
                "激活版本 {} 的文件不存在: {}
原始配置路径: {}
解析后路径: {}
项目目录: {}",
                active_version.version,
                active_version.file_path,
                file_path.display(),
                self.base_dir.display(),
                self.base_dir.join(&self.project).display()
            ));
            log::error!("{}", err);
            return Err(err);
        }

        log::info!(
            "成功验证项目 {} 版本 {} 的文件存在",
            self.project,
            active_version.version
        );

        Ok(active_version)
    }

    /// 检查项目是否启用
    pub fn is_project_active(&self) -> Result<bool, VersionError> {
        let config = ProjectConfig::load(&self.project, &self.base_dir)?;
        Ok(config.enabled)
    }

    /// 检查版本是否存在
    pub fn version_exists(&self, version: &str) -> Result<bool, VersionError> {
        let config = ProjectConfig::load(&self.project, &self.base_dir)?;
        Ok(config.versions.iter().any(|v| v.version == version))
    }

    /// 获取所有版本
    pub fn get_all_versions(&self) -> Result<Vec<VersionMeta>, VersionError> {
        MetaStorage::load_all_versions(&self.project, &self.base_dir).map_err(VersionError::from)
    }

    /// 批量加载所有项目的最新版本
    pub fn load_all_projects(
        base_dir: &Path,
    ) -> Result<(Vec<(String, String)>, LoadStats), VersionError> {
        let mut projects = Vec::new();
        let mut stats = LoadStats::default();

        if let Ok(entries) = fs::read_dir(base_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                // 检查项目配置文件（{project}.json）
                if path.is_file() && path.extension().map_or(false, |ext| ext == "json") {
                    if let Some(project_name) = path.file_stem().and_then(|s| s.to_str()) {
                        stats.total += 1;

                        // 跳过日志文件等非项目配置文件
                        if project_name == "version_logs" {
                            continue;
                        }

                        // 尝试解析配置文件
                        match ProjectConfig::load(project_name, base_dir) {
                            Ok(config) => {
                                if !config.enabled {
                                    stats.disabled += 1;
                                    log::info!("项目 {} 已禁用，跳过加载", project_name);
                                    continue;
                                }
                                stats.enabled += 1;

                                let manager = VersionManager::new(project_name, base_dir);
                                match manager.get_active() {
                                    Ok(version) => {
                                        let version_str = version.version.clone();
                                        projects
                                            .push((project_name.to_string(), version_str.clone()));
                                        stats.loaded += 1;
                                        log::info!(
                                            "成功加载项目 {} 的激活版本: {}",
                                            project_name,
                                            version_str
                                        );
                                    }
                                    Err(VersionError::NotFound(_)) => {
                                        log::info!("项目 {} 无激活版本", project_name);
                                    }
                                    Err(e) => {
                                        stats.failed += 1;
                                        log::warn!(
                                            "加载项目 {} 的激活版本失败: {}",
                                            project_name,
                                            e
                                        );
                                    }
                                }
                            }
                            Err(e) => {
                                stats.failed += 1;
                                log::warn!(
                                    "解析项目 {} 配置文件失败: {} - 文件路径: {}",
                                    project_name,
                                    e,
                                    path.display()
                                );
                            }
                        }
                    }
                }
            }
        }

        log::info!(
            "项目加载统计: 共 {} 个, 启用 {} 个, 成功加载 {} 个, 禁用 {} 个, 失败 {} 个",
            stats.total,
            stats.enabled,
            stats.loaded,
            stats.disabled,
            stats.failed
        );

        Ok((projects, stats))
    }

    /// 设置项目激活状态
    pub fn set_project_status(&self, active: bool) -> Result<(), VersionError> {
        let _lock = self
            .lock
            .lock()
            .map_err(|e| VersionError::Io(e.to_string()))?;

        // 加载项目配置
        let mut config = ProjectConfig::load(&self.project, &self.base_dir)?;

        // 更新状态
        config.enabled = active;

        // 保存配置
        let config_path = self.base_dir.join(&self.project).with_extension("json");
        let content = serde_json::to_string_pretty(&config)
            .map_err(|e| VersionError::Io(format!("序列化配置失败: {}", e)))?;
        FileStorage::save_file(&config_path, content.as_bytes())
            .map_err(|e| VersionError::Io(format!("写入配置文件失败: {}", e)))?;

        // 记录操作日志
        self.log_operation(
            "set_status",
            None,
            if active { "enabled" } else { "disabled" },
            true,
        )?;

        Ok(())
    }

    /// 删除指定版本
    pub fn delete_version(&self, version: &str) -> Result<(), VersionError> {
        let _lock = self
            .lock
            .lock()
            .map_err(|e| VersionError::Io(e.to_string()))?;

        // 加载项目配置
        let config = ProjectConfig::load(&self.project, &self.base_dir)?;

        // 验证版本存在（精确匹配）并获取文件路径
        let file_path = config
            .versions
            .iter()
            .find(|v| v.version == version)
            .map(|v| self.base_dir.join(&v.file_path))
            .ok_or_else(|| VersionError::NotFound(version.to_string()))?;

        // 检查是否为当前激活版本
        if let Ok(current) = self.get_active() {
            if current.version == version {
                return Err(VersionError::Conflict("不能删除当前激活版本".to_string()));
            }
        }

        // 先删除文件
        FileStorage::remove(&file_path).map_err(|e| {
            VersionError::Io(format!("删除文件失败: {}: {}", file_path.display(), e))
        })?;

        // 创建新配置副本并移除目标版本
        let new_config = ProjectConfig {
            versions: config
                .versions
                .into_iter()
                .filter(|v| v.version != version)
                .collect(),
            ..config
        };

        let config_path = self.base_dir.join(&self.project).with_extension("json");
        let content = serde_json::to_string_pretty(&new_config)
            .map_err(|e| VersionError::Io(format!("序列化配置失败: {}", e)))?;
        FileStorage::save_file(&config_path, content.as_bytes())
            .map_err(|e| VersionError::Io(format!("写入配置文件失败: {}", e)))?;

        self.log_operation("delete", Some(version), "", true)?;

        Ok(())
    }

    /// 删除整个项目
    pub fn delete_project(&self) -> Result<(), VersionError> {
        let _lock = self
            .lock
            .lock()
            .map_err(|e| VersionError::Io(e.to_string()))?;

        // 检查项目是否已禁用
        if self.is_project_active()? {
            return Err(VersionError::Conflict("请先禁用项目再删除".to_string()));
        }

        let project_dir = self.base_dir.join(&self.project);
        let _config_file = self.base_dir.join(format!("{}.json", &self.project));

        // 删除项目目录和配置文件
        FileStorage::remove(&project_dir)
            .map_err(|e| VersionError::Io(format!("删除项目目录失败: {}", e)))?;

        let config_file = self.base_dir.join(format!("{}.json", &self.project));
        FileStorage::remove(&config_file)
            .map_err(|e| VersionError::Io(format!("删除配置文件失败: {}", e)))?;

        self.log_operation("delete_project", None, "", true)?;
        Ok(())
    }

    /// 清理旧版本（保留指定数量）
    pub fn cleanup_versions(&self, keep: usize) -> Result<usize, VersionError> {
        let _lock = self
            .lock
            .lock()
            .map_err(|e| VersionError::Io(e.to_string()))?;

        // 加载项目配置
        let config = ProjectConfig::load(&self.project, &self.base_dir)?;
        let mut versions = config.versions;

        // 获取当前激活版本
        let active_version = versions
            .iter()
            .find(|v| v.active)
            .map(|v| v.version.clone());

        // 按上传时间降序排序（最新版本在前）
        versions.sort_by(|a, b| b.upload_time.cmp(&a.upload_time));

        // 确保激活版本在保留列表中
        if let Some(active) = &active_version {
            if !versions.iter().take(keep).any(|v| &v.version == active) {
                if let Some(pos) = versions.iter().position(|v| &v.version == active) {
                    if pos >= keep {
                        versions.swap(keep - 1, pos);
                    }
                }
            }
        }

        let to_delete = versions
            .iter()
            .enumerate()
            .filter(|(i, _)| *i >= keep)
            .map(|(_, v)| v.clone())
            .collect::<Vec<_>>();

        let mut deleted = 0;
        for version in to_delete {
            // 删除版本文件
            let file_path = self.base_dir.join(&version.file_path);
            FileStorage::remove(&file_path).map_err(|e| {
                VersionError::Io(format!("删除文件失败: {}: {}", file_path.display(), e))
            })?;

            versions.retain(|v| v.version != version.version);
            deleted += 1;
        }

        // 更新项目配置文件
        let new_config = ProjectConfig { versions, ..config };

        let config_path = self.base_dir.join(&self.project).with_extension("json");
        let content = serde_json::to_string_pretty(&new_config)
            .map_err(|e| VersionError::Io(format!("序列化配置失败: {}", e)))?;
        FileStorage::save_file(&config_path, content.as_bytes())
            .map_err(|e| VersionError::Io(format!("写入配置文件失败: {}", e)))?;

        Ok(deleted)
    }
}
