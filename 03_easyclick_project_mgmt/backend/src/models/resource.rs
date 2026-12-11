/*! 
  * EC Project Manager - 资源数据模型
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义资源管理相关数据结构
  *  - Resource: 资源实体
  *  - NewResource: 创建资源请求
  *  - UpdateResource: 更新资源请求
  *  - 文件类型管理
  *  - 文件大小管理
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serializer;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Resource {
    pub id: String,
    pub project_id: String,
    pub file_name: String,
    pub file_type: String,
    pub file_path: String,
    pub file_size: i64,
    #[serde(serialize_with = "serialize_datetime")]
    pub uploaded_at: DateTime<Utc>,
}

fn serialize_datetime<S>(dt: &DateTime<Utc>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    dt.format("%Y-%m-%d %H:%M:%S").to_string().serialize(serializer)
}

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct NewResource {
    pub file_name: String,
    pub file_type: String,
    pub file_size: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateResource {
    pub file_name: Option<String>,
}

impl Resource {
    pub fn new(project_id: String, file_name: String, file_type: String, file_path: String, file_size: i64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            project_id,
            file_name,
            file_type,
            file_path,
            file_size,
            uploaded_at: Utc::now(),
        }
    }
}
