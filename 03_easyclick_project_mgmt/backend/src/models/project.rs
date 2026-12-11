/*! 
  * EC Project Manager - 项目数据模型
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义项目相关数据结构
  *  - Project: 项目实体
  *  - NewProject: 创建项目请求
  *  - UpdateProject: 更新项目请求
  *  - 项目状态管理
  *  - 项目进度管理
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serializer;
use bigdecimal::BigDecimal;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub progress: Option<BigDecimal>,
    pub status: String,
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
pub struct NewProject {
    pub name: String,
    pub platform: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateProject {
    pub name: Option<String>,
    pub status: Option<String>,
}

impl Project {
    pub fn new(name: String, platform: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            platform,
            progress: Some(BigDecimal::from(0)),
            status: "进行".to_string(),
            created_at: Utc::now(),
        }
    }
}
