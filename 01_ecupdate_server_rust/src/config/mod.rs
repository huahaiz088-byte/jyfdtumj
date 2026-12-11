/*!
 * EasyClick 项目热更新系统 - 配置模块
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 负责加载、解析和管理应用程序配置
 *  - 支持TOML格式配置文件
 *  - 提供默认配置值
 *  - 处理配置验证和错误
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use config::{Config, Environment, File};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub paths: PathsConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub port: u16,
    pub workers: usize,
    pub upload_timeout_ms: u64,
    #[serde(alias = "maxFileSize")]
    pub max_file_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathsConfig {
    pub log_file: String,
    pub base_dir: String,
    pub projects_dir: String,
    pub logs_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub max_files: u32,
    pub max_size: u64,
}

impl AppConfig {
    pub fn load() -> Result<Self, config::ConfigError> {
        // 优先查找config.toml
        let config_path =
            Self::find_config_file().map_err(|e| config::ConfigError::Message(e.to_string()))?;

        let settings = Config::builder()
            .add_source(File::from(config_path).required(true))
            .add_source(Environment::with_prefix("APP"))
            .build()?;

        let config = match settings.try_deserialize::<AppConfig>() {
            Ok(c) => c,
            Err(_) => AppConfig::default(),
        };

        // 配置加载成功，静默返回

        Ok(config)
    }

    fn find_config_file() -> Result<PathBuf, Box<dyn std::error::Error>> {
        // 查找配置文件路径
        let paths = [
            "./config.toml",
            "/etc/updateEC/config.toml",
            "api/config.toml",
        ];

        for path in &paths {
            let path = PathBuf::from(path);
            if path.exists() {
                return Ok(path);
            }
        }

        Err("找不到配置文件".into())
    }
}

impl TryFrom<Config> for AppConfig {
    type Error = config::ConfigError;

    fn try_from(settings: Config) -> Result<Self, Self::Error> {
        settings.try_deserialize()
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            server: ServerConfig {
                port: 3008,
                workers: 4,
                upload_timeout_ms: 300000,
                max_file_size: 50 * 1024 * 1024,
            },
            paths: PathsConfig {
                log_file: "server.log".to_string(), // 相对于logs目录
                base_dir: "api".to_string(),
                projects_dir: "projects".to_string(), // 空字符串表示直接使用base_dir
                logs_dir: "logs".to_string(),
            },
            logging: LoggingConfig {
                max_files: 3,
                max_size: 1048576,
            },
        }
    }
}
