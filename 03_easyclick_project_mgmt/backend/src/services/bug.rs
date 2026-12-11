/*! 
  * EC Project Manager - Bug跟踪服务模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责Bug跟踪相关业务逻辑
  *  - 创建Bug
  *  - 查询Bug列表
  *  - 查询Bug详情
  *  - 更新Bug信息
  *  - 更新Bug状态
  *  - 删除Bug
  *  - 下载Bug附件
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use crate::models::bug::{Bug, NewBug, UpdateBug};
use crate::utils::paths::ProjectPaths;
use sqlx::MySqlPool;
use std::fs;
use std::path::Path;

pub struct BugService;

impl BugService {
    pub async fn create(pool: &MySqlPool, project_id: String, new_bug: NewBug, file_data: Option<Vec<u8>>) -> Result<Bug, sqlx::Error> {
        let file_name = format!("{}.zip", uuid::Uuid::new_v4());
        let file_path = ProjectPaths::bug_file(&project_id, &file_name);
        
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }

        if let Some(data) = file_data {
            fs::write(&file_path, &data)?;
        }

        let mut bug = Bug::new(project_id.clone(), new_bug.title, file_path.to_string_lossy().to_string());
        bug.description = new_bug.description;
        bug.priority = new_bug.priority;

        let mut conn = pool.begin().await?;

        sqlx::query(
            "INSERT INTO bugs (id, project_id, title, description, file_path, status, priority) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&bug.id)
        .bind(&bug.project_id)
        .bind(&bug.title)
        .bind(&bug.description)
        .bind(&bug.file_path)
        .bind(&bug.status)
        .bind(&bug.priority)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        Ok(bug)
    }

    pub async fn list(pool: &MySqlPool, project_id: &str, search: Option<String>, status: Option<String>) -> Result<Vec<Bug>, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let bugs = match (search, status) {
            (Some(search_term), Some(status_filter)) => {
                sqlx::query_as(
                    "SELECT * FROM bugs WHERE project_id = ? AND (title LIKE ? OR description LIKE ?) AND status = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .bind(format!("%{}%", search_term))
                .bind(format!("%{}%", search_term))
                .bind(status_filter)
                .fetch_all(&mut *conn)
                .await?
            }
            (Some(search_term), None) => {
                sqlx::query_as(
                    "SELECT * FROM bugs WHERE project_id = ? AND (title LIKE ? OR description LIKE ?) ORDER BY created_at DESC"
                )
                .bind(project_id)
                .bind(format!("%{}%", search_term))
                .bind(format!("%{}%", search_term))
                .fetch_all(&mut *conn)
                .await?
            }
            (None, Some(status_filter)) => {
                sqlx::query_as(
                    "SELECT * FROM bugs WHERE project_id = ? AND status = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .bind(status_filter)
                .fetch_all(&mut *conn)
                .await?
            }
            (None, None) => {
                sqlx::query_as(
                    "SELECT * FROM bugs WHERE project_id = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .fetch_all(&mut *conn)
                .await?
            }
        };

        Ok(bugs)
    }

    pub async fn get(pool: &MySqlPool, id: &str) -> Result<Bug, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let bug = sqlx::query_as(
            "SELECT * FROM bugs WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(bug)
    }

    pub async fn update(pool: &MySqlPool, id: &str, update: UpdateBug) -> Result<Bug, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let mut query = "UPDATE bugs SET".to_string();
        let mut params: Vec<String> = Vec::new();
        let mut values: Vec<String> = Vec::new();

        if let Some(title) = update.title {
            params.push("title = ?".to_string());
            values.push(title);
        }

        if let Some(description) = update.description {
            params.push("description = ?".to_string());
            values.push(description);
        }

        if let Some(priority) = update.priority {
            params.push("priority = ?".to_string());
            values.push(priority);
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
        } else if values.len() == 3 {
            sqlx::query(&query)
                .bind(&values[0])
                .bind(&values[1])
                .bind(&values[2])
                .bind(id)
                .execute(&mut *conn)
                .await?;
        }

        conn.commit().await?;

        Self::get(pool, id).await
    }

    pub async fn update_status(pool: &MySqlPool, id: &str, status: String) -> Result<Bug, sqlx::Error> {
        let mut conn = pool.begin().await?;

        sqlx::query(
            "UPDATE bugs SET status = ? WHERE id = ?"
        )
        .bind(&status)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        Self::get(pool, id).await
    }

    pub async fn delete(pool: &MySqlPool, id: &str) -> Result<(), sqlx::Error> {
        let mut conn = pool.begin().await?;

        let bug = sqlx::query_as::<_, Bug>(
            "SELECT * FROM bugs WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        sqlx::query(
            "DELETE FROM bugs WHERE id = ?"
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        let bug_file_path = Path::new(&bug.file_path);
        if bug_file_path.exists() {
            fs::remove_file(&bug_file_path)?;
        }

        Ok(())
    }
}
