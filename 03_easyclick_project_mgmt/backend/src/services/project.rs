/*! 
  * EC Project Manager - 项目服务模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责项目相关业务逻辑
  *  - 创建项目
  *  - 查询项目列表
  *  - 查询项目详情
  *  - 更新项目信息
  *  - 删除项目
  *  - 获取项目统计数据
  *  - 获取仪表盘统计数据
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use crate::models::project::{Project, NewProject, UpdateProject};
use crate::utils::paths::ProjectPaths;
use sqlx::MySqlPool;
use std::fs;

pub struct ProjectService;

impl ProjectService {
    pub async fn create(pool: &MySqlPool, new_project: NewProject) -> Result<Project, sqlx::Error> {
        let project = Project::new(new_project.name, new_project.platform);
        
        let mut conn = pool.begin().await?;
        
        sqlx::query(
            "INSERT INTO projects (id, name, platform, progress, status) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&project.id)
        .bind(&project.name)
        .bind(&project.platform)
        .bind(&project.progress)
        .bind(&project.status)
        .execute(&mut *conn)
        .await?;
        
        conn.commit().await?;

        fs::create_dir_all(ProjectPaths::updates(&project.id))?;
        fs::create_dir_all(ProjectPaths::bugs(&project.id))?;
        fs::create_dir_all(ProjectPaths::resources(&project.id))?;

        Ok(project)
    }

    pub async fn list(pool: &MySqlPool, name: Option<String>) -> Result<Vec<Project>, sqlx::Error> {
        let mut conn = pool.begin().await?;
        
        let projects = if let Some(search_name) = name {
            sqlx::query_as(
                "SELECT * FROM projects WHERE name LIKE ? ORDER BY created_at DESC"
            )
            .bind(format!("%{}%", search_name))
            .fetch_all(&mut *conn)
            .await?
        } else {
            sqlx::query_as(
                "SELECT * FROM projects ORDER BY created_at DESC"
            )
            .fetch_all(&mut *conn)
            .await?
        };

        Ok(projects)
    }

    pub async fn get(pool: &MySqlPool, id: &str) -> Result<Project, sqlx::Error> {
        let mut conn = pool.begin().await?;
        
        let project = sqlx::query_as(
            "SELECT * FROM projects WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(project)
    }

    pub async fn update(pool: &MySqlPool, id: &str, update: UpdateProject) -> Result<Project, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let mut query = "UPDATE projects SET".to_string();
        let mut params: Vec<String> = Vec::new();
        let mut values: Vec<String> = Vec::new();

        if let Some(name) = update.name {
            params.push("name = ?".to_string());
            values.push(name);
        }

        if let Some(status) = update.status {
            params.push("status = ?".to_string());
            values.push(status);
        }

        if params.is_empty() {
            return Err(sqlx::Error::RowNotFound);
        }

        query = format!("{} {} WHERE id = ?", query, params.join(", "));

        if values.len() == 1 {
            sqlx::query(&query)
                .bind(&values[0])
                .bind(id)
                .execute(&mut *conn)
                .await?;
        } else if values.len() == 2 {
            sqlx::query(&query)
                .bind(&values[0])
                .bind(&values[1])
                .bind(id)
                .execute(&mut *conn)
                .await?;
        }

        conn.commit().await?;

        Self::get(pool, id).await
    }

    pub async fn delete(pool: &MySqlPool, id: &str) -> Result<(), sqlx::Error> {
        let mut conn = pool.begin().await?;

        sqlx::query(
            "DELETE FROM projects WHERE id = ?"
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        let project_dir = ProjectPaths::root(id);
        if project_dir.exists() {
            fs::remove_dir_all(&project_dir)?;
        }

        Ok(())
    }

    pub async fn get_stats(pool: &MySqlPool, id: &str) -> Result<serde_json::Value, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let total_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE project_id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        let new_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE project_id = ? AND status = 'New'"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        let fixed_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE project_id = ? AND status = 'Fixed'"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        let rejected_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE project_id = ? AND status = 'Rejected'"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        let total_resources: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM resources WHERE project_id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        let total_updates: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM hot_updates WHERE project_id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        let enabled_updates: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM hot_updates WHERE project_id = ? AND is_enabled = true"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(serde_json::json!({
            "project_id": id,
            "total_bugs": total_bugs,
            "new_bugs": new_bugs,
            "fixed_bugs": fixed_bugs,
            "rejected_bugs": rejected_bugs,
            "total_resources": total_resources,
            "total_updates": total_updates,
            "enabled_updates": enabled_updates
        }))
    }

    pub async fn get_dashboard_stats(pool: &MySqlPool) -> Result<serde_json::Value, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let total_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects"
        )
        .fetch_one(&mut *conn)
        .await?;

        let android_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE platform = 'android'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let ios_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE platform = 'ios'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let total_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs"
        )
        .fetch_one(&mut *conn)
        .await?;

        let new_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE status = 'New'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let fixed_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE status = 'Fixed'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let rejected_bugs: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM bugs WHERE status = 'Rejected'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let in_progress_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE status = '进行'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let paused_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE status = '暂停'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let maintenance_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE status = '维护'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let completed_projects: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM projects WHERE status = '结束'"
        )
        .fetch_one(&mut *conn)
        .await?;

        let total_updates: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM hot_updates"
        )
        .fetch_one(&mut *conn)
        .await?;

        let enabled_updates: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM hot_updates WHERE is_enabled = true"
        )
        .fetch_one(&mut *conn)
        .await?;

        Ok(serde_json::json!({
            "total_projects": total_projects,
            "android_projects": android_projects,
            "ios_projects": ios_projects,
            "total_bugs": total_bugs,
            "new_bugs": new_bugs,
            "fixed_bugs": fixed_bugs,
            "rejected_bugs": rejected_bugs,
            "in_progress_projects": in_progress_projects,
            "paused_projects": paused_projects,
            "maintenance_projects": maintenance_projects,
            "completed_projects": completed_projects,
            "total_updates": total_updates,
            "enabled_updates": enabled_updates
        }))
    }
}
