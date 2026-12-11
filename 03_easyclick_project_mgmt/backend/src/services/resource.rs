/*! 
  * EC Project Manager - 资源管理服务模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责资源管理相关业务逻辑
  *  - 上传资源文件
  *  - 查询资源列表
  *  - 查询资源详情
  *  - 更新资源信息
  *  - 删除资源
  *  - 支持多文件上传
  *  - 文件类型识别
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use crate::models::resource::{Resource, UpdateResource};
use crate::utils::paths::ProjectPaths;
use sqlx::MySqlPool;
use std::fs;
use std::path::Path;

pub struct ResourceService;

impl ResourceService {
    pub async fn upload(pool: &MySqlPool, project_id: String, files: Vec<(String, Vec<u8>)>) -> Result<Vec<Resource>, sqlx::Error> {
        let mut uploaded_resources: Vec<Resource> = Vec::new();

        for (file_name, file_data) in files {
            let file_size = file_data.len() as i64;
            let file_path = ProjectPaths::resource_file(&project_id, &file_name);
            
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&file_path, &file_data)?;

            let file_ext = Path::new(&file_name)
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();

            let resource = Resource::new(
                project_id.clone(),
                file_name.clone(),
                file_ext,
                file_path.to_string_lossy().to_string(),
                file_size,
            );

            let mut conn = pool.begin().await?;

            sqlx::query(
                "INSERT INTO resources (id, project_id, file_name, file_type, file_path, file_size) VALUES (?, ?, ?, ?, ?, ?)"
            )
            .bind(&resource.id)
            .bind(&resource.project_id)
            .bind(&resource.file_name)
            .bind(&resource.file_type)
            .bind(&resource.file_path)
            .bind(&resource.file_size)
            .execute(&mut *conn)
            .await?;

            conn.commit().await?;

            uploaded_resources.push(resource);
        }

        Ok(uploaded_resources)
    }

    pub async fn list(pool: &MySqlPool, project_id: &str, name: Option<String>, file_type: Option<String>) -> Result<Vec<Resource>, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let resources = match (name, file_type) {
            (Some(search_name), Some(type_filter)) => {
                sqlx::query_as(
                    "SELECT * FROM resources WHERE project_id = ? AND file_name LIKE ? AND file_type = ? ORDER BY uploaded_at DESC"
                )
                .bind(project_id)
                .bind(format!("%{}%", search_name))
                .bind(type_filter)
                .fetch_all(&mut *conn)
                .await?
            }
            (Some(search_name), None) => {
                sqlx::query_as(
                    "SELECT * FROM resources WHERE project_id = ? AND file_name LIKE ? ORDER BY uploaded_at DESC"
                )
                .bind(project_id)
                .bind(format!("%{}%", search_name))
                .fetch_all(&mut *conn)
                .await?
            }
            (None, Some(type_filter)) => {
                sqlx::query_as(
                    "SELECT * FROM resources WHERE project_id = ? AND file_type = ? ORDER BY uploaded_at DESC"
                )
                .bind(project_id)
                .bind(type_filter)
                .fetch_all(&mut *conn)
                .await?
            }
            (None, None) => {
                sqlx::query_as(
                    "SELECT * FROM resources WHERE project_id = ? ORDER BY uploaded_at DESC"
                )
                .bind(project_id)
                .fetch_all(&mut *conn)
                .await?
            }
        };

        Ok(resources)
    }

    pub async fn get(pool: &MySqlPool, id: &str) -> Result<Resource, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let resource = sqlx::query_as(
            "SELECT * FROM resources WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(resource)
    }

    pub async fn update(pool: &MySqlPool, id: &str, update: UpdateResource) -> Result<Resource, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let mut query = "UPDATE resources SET".to_string();
        let mut params: Vec<String> = Vec::new();
        let mut values: Vec<String> = Vec::new();

        if let Some(file_name) = update.file_name {
            params.push("file_name = ?".to_string());
            values.push(file_name);
        }

        if params.is_empty() {
            return Err(sqlx::Error::RowNotFound);
        }

        query = format!("{} {} WHERE id = ?", query, params.join(", "));

        sqlx::query(&query)
            .bind(&values[0])
            .bind(id)
            .execute(&mut *conn)
            .await?;

        conn.commit().await?;

        Self::get(pool, id).await
    }

    pub async fn delete(pool: &MySqlPool, id: &str) -> Result<(), sqlx::Error> {
        let mut conn = pool.begin().await?;

        let resource = sqlx::query_as::<_, Resource>(
            "SELECT * FROM resources WHERE id = ?"
        )
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;

        sqlx::query(
            "DELETE FROM resources WHERE id = ?"
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        let resource_file_path = Path::new(&resource.file_path);
        if resource_file_path.exists() {
            fs::remove_file(&resource_file_path)?;
        }

        Ok(())
    }
}
