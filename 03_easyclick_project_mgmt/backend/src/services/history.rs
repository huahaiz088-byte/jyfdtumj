/*! 
  * EC Project Manager - 操作历史服务模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责操作历史相关业务逻辑
  *  - 创建操作历史记录
  *  - 查询操作历史列表
  *  - 删除操作历史记录
  *  - 支持按资源类型筛选
  *  - 支持按操作类型筛选
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use crate::models::history::{OperationHistory, NewOperationHistory};
use sqlx::MySqlPool;

pub struct HistoryService;

impl HistoryService {
    pub async fn create(pool: &MySqlPool, project_id: String, new_history: NewOperationHistory) -> Result<OperationHistory, sqlx::Error> {
        let history = OperationHistory::new(
            project_id,
            new_history.operation_type,
            new_history.resource_type,
            new_history.resource_id,
            new_history.resource_name,
            new_history.operator,
            new_history.details,
        );

        let mut conn = pool.begin().await?;

        sqlx::query(
            "INSERT INTO operation_history (id, project_id, operation_type, resource_type, resource_id, resource_name, operator, details) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&history.id)
        .bind(&history.project_id)
        .bind(&history.operation_type)
        .bind(&history.resource_type)
        .bind(&history.resource_id)
        .bind(&history.resource_name)
        .bind(&history.operator)
        .bind(&history.details)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        Ok(history)
    }

    pub async fn list(pool: &MySqlPool, project_id: &str, resource_type: Option<String>, operation_type: Option<String>) -> Result<Vec<OperationHistory>, sqlx::Error> {
        let mut conn = pool.begin().await?;

        let history = match (resource_type, operation_type) {
            (Some(res_type), Some(op_type)) => {
                sqlx::query_as(
                    "SELECT * FROM operation_history WHERE project_id = ? AND resource_type = ? AND operation_type = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .bind(res_type)
                .bind(op_type)
                .fetch_all(&mut *conn)
                .await?
            }
            (Some(res_type), None) => {
                sqlx::query_as(
                    "SELECT * FROM operation_history WHERE project_id = ? AND resource_type = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .bind(res_type)
                .fetch_all(&mut *conn)
                .await?
            }
            (None, Some(op_type)) => {
                sqlx::query_as(
                    "SELECT * FROM operation_history WHERE project_id = ? AND operation_type = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .bind(op_type)
                .fetch_all(&mut *conn)
                .await?
            }
            (None, None) => {
                sqlx::query_as(
                    "SELECT * FROM operation_history WHERE project_id = ? ORDER BY created_at DESC"
                )
                .bind(project_id)
                .fetch_all(&mut *conn)
                .await?
            }
        };

        Ok(history)
    }

    pub async fn delete(pool: &MySqlPool, id: &str) -> Result<(), sqlx::Error> {
        let mut conn = pool.begin().await?;

        sqlx::query(
            "DELETE FROM operation_history WHERE id = ?"
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;

        conn.commit().await?;

        Ok(())
    }
}
