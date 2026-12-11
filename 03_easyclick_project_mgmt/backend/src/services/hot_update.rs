/*! 
  * EC Project Manager - 热更新服务模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责热更新相关业务逻辑
  *  - 检查上传版本
  *  - 上传热更新文件
  *  - 查询热更新列表
  *  - 启用/禁用版本
  *  - 检查更新
  *  - 下载热更新文件
  *  - 删除热更新版本
  *  - 版本比较
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use crate::models::hot_update::HotUpdate;
use crate::utils::paths::ProjectPaths;
use sqlx::MySqlPool;
use std::fs;
use std::path::Path;
use md5::{Md5, Digest};
use hex;

pub struct HotUpdateService;

impl HotUpdateService {
    pub async fn check_upload(pool: &MySqlPool, project_id: &str, version: &str) -> Result<serde_json::Value, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let existing_updates: Vec<HotUpdate> = sqlx::query_as(
            "SELECT * FROM hot_updates WHERE project_id = ?"
        )
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await?;

        if existing_updates.is_empty() {
            return Ok(serde_json::json!({
                "action": "direct_upload",
                "message": "首次上传，直接上传并启用"
            }));
        }

        let enabled_version = existing_updates.iter().find(|u| u.is_enabled);

        let version_exists = existing_updates.iter().any(|u| u.version == version);

        if version_exists {
            return Ok(serde_json::json!({
                "action": "confirm_override",
                "message": "版本已存在，是否覆盖并启用？",
                "current_enabled_version": enabled_version.map(|v| v.version.clone()).unwrap_or_default(),
                "upload_version": version,
                "version_compare": "equal"
            }));
        }

        if let Some(enabled) = enabled_version {
            let compare_result = Self::compare_versions(version, &enabled.version);
            return Ok(serde_json::json!({
                "action": if compare_result > 0 { "confirm_upgrade" } else { "confirm_downgrade" },
                "message": if compare_result > 0 {
                    format!("🟢 版本高于当前启用版本({} → {})，确认升级？", enabled.version, version)
                } else {
                    format!("🔴 版本低于当前启用版本({} → {})，确认降级？", enabled.version, version)
                },
                "current_enabled_version": enabled.version,
                "upload_version": version,
                "version_compare": if compare_result > 0 { "higher" } else { "lower" }
            }));
        }

        Ok(serde_json::json!({
            "action": "direct_upload",
            "message": "直接上传并启用"
        }))
    }

    pub async fn upload(pool: &MySqlPool, project_id: &str, version: String, file_data: Vec<u8>, md5: Option<String>, dialog: bool, msg: Option<String>, force: bool, download_timeout: i32, confirmed: bool) -> Result<HotUpdate, sqlx::Error> {
        if !confirmed {
            return Err(sqlx::Error::RowNotFound);
        }

        let mut conn = pool.begin().await?;

        let file_path = ProjectPaths::update_file(project_id, &version);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&file_path, &file_data)?;

        let md5_hash = if let Some(client_md5) = md5 {
            if client_md5.is_empty() {
                let mut hasher = Md5::new();
                hasher.update(&file_data);
                hex::encode(hasher.finalize())
            } else {
                client_md5
            }
        } else {
            let mut hasher = Md5::new();
            hasher.update(&file_data);
            hex::encode(hasher.finalize())
        };

        let existing_update = sqlx::query_as::<_, HotUpdate>(
            "SELECT * FROM hot_updates WHERE project_id = ? AND version = ?"
        )
        .bind(project_id)
        .bind(&version)
        .fetch_optional(&mut *conn)
        .await?;

        if let Some(existing) = existing_update {
            let old_file_path = Path::new(&existing.file_path);
            if old_file_path.exists() {
                fs::remove_file(&old_file_path)?;
            }
            sqlx::query(
                "DELETE FROM hot_updates WHERE id = ?"
            )
            .bind(&existing.id)
            .execute(&mut *conn)
            .await?;
        }

        sqlx::query(
            "UPDATE hot_updates SET is_enabled = false WHERE project_id = ?"
        )
        .bind(project_id)
        .execute(&mut *conn)
        .await?;

        let mut update = HotUpdate::new(project_id.to_string(), version.clone(), file_path.to_string_lossy().to_string());
        update.dialog = dialog;
        update.msg = if msg.is_none() || msg.as_ref().map(|s| s.is_empty()).unwrap_or(true) {
            Some("优化部分功能".to_string())
        } else {
            msg
        };
        update.force = force;
        update.download_timeout = download_timeout;
        update.md5 = Some(md5_hash);
        update.is_enabled = true;

        sqlx::query(
            "INSERT INTO hot_updates (id, project_id, version, file_path, is_enabled, dialog, msg, `force`, md5, download_timeout) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&update.id)
        .bind(&update.project_id)
        .bind(&update.version)
        .bind(&update.file_path)
        .bind(&update.is_enabled)
        .bind(&update.dialog)
        .bind(&update.msg)
        .bind(&update.force)
        .bind(&update.md5)
        .bind(&update.download_timeout)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        Ok(update)
    }

    pub async fn list(pool: &MySqlPool, project_id: &str, version: Option<String>) -> Result<Vec<HotUpdate>, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let updates = if let Some(search_version) = version {
            sqlx::query_as(
                "SELECT * FROM hot_updates WHERE project_id = ? AND version LIKE ? ORDER BY created_at DESC"
            )
            .bind(project_id)
            .bind(format!("%{}%", search_version))
            .fetch_all(&mut *conn)
            .await?
        } else {
            sqlx::query_as(
                "SELECT * FROM hot_updates WHERE project_id = ? ORDER BY created_at DESC"
            )
            .bind(project_id)
            .fetch_all(&mut *conn)
            .await?
        };

        Ok(updates)
    }

    pub async fn enable(pool: &MySqlPool, project_id: &str, version_id: &str) -> Result<HotUpdate, sqlx::Error> {
        let mut conn = pool.begin().await?;

        sqlx::query(
            "UPDATE hot_updates SET is_enabled = false WHERE project_id = ?"
        )
        .bind(project_id)
        .execute(&mut *conn)
        .await?;

        sqlx::query(
            "UPDATE hot_updates SET is_enabled = true WHERE id = ?"
        )
        .bind(version_id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        Self::get(pool, version_id).await
    }

    pub async fn get(pool: &MySqlPool, id: &str) -> Result<HotUpdate, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let update = sqlx::query_as(
            "SELECT * FROM hot_updates WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(update)
    }

    pub async fn get_by_version(pool: &MySqlPool, project_id: &str, version: &str) -> Result<HotUpdate, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let update = sqlx::query_as(
            "SELECT * FROM hot_updates WHERE project_id = ? AND version = ?"
        )
        .bind(project_id)
        .bind(version)
        .fetch_one(&mut *conn)
        .await?;

        Ok(update)
    }

    pub async fn get_enabled(pool: &MySqlPool, project_id: &str, client_version: Option<String>) -> Result<Option<HotUpdate>, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let mut update = sqlx::query_as::<_, HotUpdate>(
            "SELECT * FROM hot_updates WHERE project_id = ? AND is_enabled = true"
        )
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?;

        if let Some(ref mut update) = update {
            if let Some(client_ver) = client_version {
                let compare_result = Self::compare_versions(&client_ver, &update.version);
                let original_msg = update.msg.as_deref().unwrap_or("优化部分功能");
                let new_msg = if compare_result > 0 {
                    format!("🔴 版本降级 {}→{}\n{}", client_ver, update.version, original_msg)
                } else if compare_result < 0 {
                    format!("🟢 版本升级 {}→{}\n{}", client_ver, update.version, original_msg)
                } else {
                    format!("当前版本({})已是最新版本，无需更新", update.version)
                };
                update.msg = Some(new_msg);
            }
        }

        Ok(update)
    }

    pub async fn delete(pool: &MySqlPool, project_id: &str, version_id: &str) -> Result<(), sqlx::Error> {
        let mut conn = pool.begin().await?;

        let update = sqlx::query_as::<_, HotUpdate>(
            "SELECT * FROM hot_updates WHERE id = ? AND project_id = ?"
        )
        .bind(version_id)
        .bind(project_id)
        .fetch_one(&mut *conn)
        .await?;

        if update.is_enabled {
            return Err(sqlx::Error::RowNotFound);
        }

        sqlx::query(
            "DELETE FROM hot_updates WHERE id = ?"
        )
        .bind(version_id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        if Path::new(&update.file_path).exists() {
            fs::remove_file(&update.file_path)?;
        }

        Ok(())
    }

    fn compare_versions(v1: &str, v2: &str) -> i32 {
        let v1_clean = v1.trim_start_matches('v').trim();
        let v2_clean = v2.trim_start_matches('v').trim();

        let v1_parts: Vec<&str> = v1_clean.split('.').collect();
        let v2_parts: Vec<&str> = v2_clean.split('.').collect();

        let max_len = v1_parts.len().max(v2_parts.len());

        for i in 0..max_len {
            let v1_part = v1_parts.get(i).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            let v2_part = v2_parts.get(i).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);

            if v1_part > v2_part {
                return 1;
            } else if v1_part < v2_part {
                return -1;
            }
        }

        0
    }
}
