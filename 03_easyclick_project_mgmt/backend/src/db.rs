/*! 
  * EC Project Manager - 数据库连接模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责数据库连接池管理
  *  - 建立数据库连接
  *  - 管理连接池
  *  - 提供全局连接池访问
  *  - 初始化数据库连接
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use sqlx::{MySql, Pool, mysql::MySqlPoolOptions};
use std::sync::Arc;
use std::sync::Mutex;

pub type DbPool = Pool<MySql>;

static POOL: Mutex<Option<Arc<DbPool>>> = Mutex::new(None);

pub fn get_pool() -> Arc<DbPool> {
    POOL.lock().unwrap().as_ref().expect("Database pool not initialized").clone()
}

pub async fn establish_connection() -> DbPool {
    let database_url = &crate::config::CONFIG.database.url;
    let max_connections = crate::config::CONFIG.database.max_connections;

    MySqlPoolOptions::new()
        .max_connections(max_connections)
        .connect(database_url)
        .await
        .expect("Failed to create pool")
}

pub async fn init_pool() {
    let pool = establish_connection().await;
    let mut pool_ref = POOL.lock().unwrap();
    *pool_ref = Some(Arc::new(pool));
}
