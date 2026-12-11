/*! 
  * EC Project Manager - Bug数据模型
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义Bug跟踪相关数据结构
  *  - Bug: Bug实体
  *  - NewBug: 创建Bug请求
  *  - UpdateBug: 更新Bug请求
  *  - Bug状态管理（New/Fixed/Rejected）
  *  - Bug优先级管理（High/Medium/Low）
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serializer;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Bug {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub description: Option<String>,
    pub file_path: String,
    pub status: String,
    pub priority: String,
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
pub struct NewBug {
    pub title: String,
    pub description: Option<String>,
    pub priority: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateBug {
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<String>,
}

impl Bug {
    pub fn new(project_id: String, title: String, file_path: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            project_id,
            title,
            description: None,
            file_path,
            status: "New".to_string(),
            priority: "Medium".to_string(),
            created_at: Utc::now(),
        }
    }
}
