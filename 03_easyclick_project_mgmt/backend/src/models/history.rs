/*! 
  * EC Project Manager - 操作历史数据模型
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义操作历史相关数据结构
  *  - OperationHistory: 操作历史实体
  *  - NewOperationHistory: 创建操作历史请求
  *  - 操作类型管理（create/update/delete/upload等）
  *  - 资源类型管理（project/update/bug/resource等）
  *  - 操作详情记录
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serializer;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OperationHistory {
    pub id: String,
    pub project_id: String,
    pub operation_type: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub resource_name: String,
    pub operator: String,
    pub details: Option<serde_json::Value>,
    #[serde(serialize_with = "serialize_datetime")]
    pub created_at: DateTime<Utc>,
}

fn serialize_datetime<S>(dt: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    dt.format("%Y-%m-%d %H:%M:%S").to_string().serialize(serializer)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewOperationHistory {
    pub operation_type: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub resource_name: String,
    pub operator: String,
    pub details: Option<serde_json::Value>,
}

impl OperationHistory {
    pub fn new(
        project_id: String,
        operation_type: String,
        resource_type: String,
        resource_id: Option<String>,
        resource_name: String,
        operator: String,
        details: Option<serde_json::Value>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            project_id,
            operation_type,
            resource_type,
            resource_id,
            resource_name,
            operator,
            details,
            created_at: Utc::now(),
        }
    }
}
