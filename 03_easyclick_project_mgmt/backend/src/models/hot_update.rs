/*! 
  * EC Project Manager - 热更新数据模型
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义热更新相关数据结构
  *  - HotUpdate: 热更新实体
  *  - NewHotUpdate: 创建热更新请求
  *  - 版本管理
  *  - 强制更新配置
  *  - MD5校验
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serializer;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct HotUpdate {
    pub id: String,
    pub project_id: String,
    pub version: String,
    pub file_path: String,
    pub is_enabled: bool,
    pub dialog: bool,
    pub msg: Option<String>,
    pub force: bool,
    pub md5: Option<String>,
    pub download_timeout: i32,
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
#[allow(dead_code)]
pub struct NewHotUpdate {
    pub version: String,
    pub dialog: bool,
    pub msg: Option<String>,
    pub force: bool,
    pub download_timeout: i32,
}

impl HotUpdate {
    pub fn new(project_id: String, version: String, file_path: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            project_id,
            version,
            file_path,
            is_enabled: false,
            dialog: true,
            msg: None,
            force: false,
            md5: None,
            download_timeout: 300,
            created_at: Utc::now(),
        }
    }
}
