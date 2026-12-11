/*!
* EasyClick 项目热更新系统 - 服务器端 [RUST重构优化版]
*
* @auth
pub(crate)or 老鬼 <1156346325@qq.com>
* @version 2.0.0 [RUST重构版]
* @license MIT
* @copyright (c) 2025 EasyClick Team
* @description 主程序入口 - 负责初始化并启动HTTP服务
* @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
*
* 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
*/

use crate::storage::file::FileStorage;
use chrono::Utc;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs::{self, File};
use std::io::{self, BufRead};
use std::path::PathBuf;
use std::sync::Mutex;
use thiserror::Error;

lazy_static::lazy_static! {
    pub(crate) static ref LOG_LOCK: Mutex<()> = Mutex::new(());
}

#[derive(Error, Debug)]
pub enum LogError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Log file not found")]
    NotFound,
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum LogLevel {
    Critical = 0, // 最高级别
    Error = 1,
    Warn = 2,
    Request = 3,
    Update = 4,
    Download = 5,
    Info = 6, // 最低级别
}

#[derive(Debug, Clone)]
pub struct LogMeta {
    pub client_ip: Option<String>,
    pub project: Option<String>,
    pub request_id: Option<String>,
    pub method: Option<String>,
    pub path: Option<String>,
    pub status_code: Option<u16>,
    pub duration_ms: Option<u128>,
    pub user_agent: Option<String>,
}

/// 简单日志记录器
pub struct SimpleLogger {
    log_path: PathBuf,
    level: LogLevel,
}

impl SimpleLogger {
    /// 安全重置文件指针（用于清空日志后调用）
    pub fn reset_file_pointer(&self) -> std::io::Result<()> {
        let _ = File::create(&self.log_path)?; // 重新打开文件会重置指针
        Ok(())
    }

    /// 创建新日志实例
    pub fn new(log_dir: &str, level: LogLevel) -> Result<Self, LogError> {
        println!("SimpleLogger初始化 - 输入路径: {}", log_dir);

        // 构建路径(不使用canonicalize)
        let log_path = PathBuf::from(log_dir).join("server.log");
        println!("SimpleLogger构建的日志路径: {}", log_path.display());

        // 验证路径格式
        if log_path.to_str().is_none() {
            return Err(LogError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("无效的日志路径: {}", log_dir),
            )));
        }

        // 确保目录存在且有写入权限
        if let Some(parent) = log_path.parent() {
            // 创建目录(如果不存在)
            if !parent.exists() {
                fs::create_dir_all(parent).map_err(|e| {
                    LogError::Io(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        format!("无法创建日志目录 {}: {}", parent.display(), e),
                    ))
                })?;
            }

            // 验证目录可写
            let test_file = parent.join(".write_test");
            match fs::write(&test_file, b"test") {
                Ok(_) => {
                    fs::remove_file(&test_file).ok(); // 清理测试文件
                }
                Err(e) => {
                    return Err(LogError::Io(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        format!("日志目录不可写 {}: {}", parent.display(), e),
                    )));
                }
            }
        }

        Ok(Self { log_path, level })
    }

    /// 记录日志
    pub fn log(
        &self,
        level: LogLevel,
        message: &str,
        meta: Option<LogMeta>,
    ) -> Result<(), LogError> {
        if (level as u8) > (self.level as u8) {
            return Ok(());
        }

        let json_value = json!({
            "timestamp": Utc::now().format("%Y-%m-%dT%H:%M:%S%.fZ").to_string(),
            "level": match level {
                LogLevel::Error => "ERROR",
                LogLevel::Warn => "WARN",
                LogLevel::Info => "INFO",
                LogLevel::Critical => "CRITICAL",
                LogLevel::Request => "REQUEST",
                LogLevel::Update => "UPDATE",
                LogLevel::Download => "DOWNLOAD",
            }.to_uppercase(),
            "message": message,
            "clientIP": meta.as_ref().and_then(|m| m.client_ip.clone()),
            "project": meta.as_ref().and_then(|m| m.project.clone()),
            "requestId": meta.as_ref().and_then(|m| m.request_id.clone()),
            "method": meta.as_ref().and_then(|m| m.method.clone()),
            "path": meta.as_ref().and_then(|m| m.path.clone()),
            "statusCode": meta.as_ref().and_then(|m| m.status_code),
            "durationMs": meta.as_ref().and_then(|m| m.duration_ms),
            "userAgent": meta.as_ref().and_then(|m| m.user_agent.clone())
        });

        let entry = json_value.to_string() + "\n";

        let _lock = LOG_LOCK.lock().unwrap();

        // 检查并执行轮转(如果需要)
        let needs_rotation = fs::metadata(&self.log_path)
            .map(|m| m.len() > 1_000_000)
            .unwrap_or(false);

        if needs_rotation {
            self.rotate_log_if_needed().map_err(|e| {
                LogError::Io(io::Error::new(
                    io::ErrorKind::Other,
                    format!("日志轮转失败: {}", e),
                ))
            })?;
        }

        // 确保轮转完成后再写入
        FileStorage::append_file(&self.log_path, entry.as_bytes())
            .map_err(|e| LogError::Io(io::Error::new(e.kind(), format!("写入日志失败: {}", e))))
    }

    /// 快捷方法 - 错误日志
    pub fn error(&self, msg: &str) -> Result<(), LogError> {
        self.log(LogLevel::Error, msg, None)
    }

    /// 快捷方法 - 警告日志
    pub fn warn(&self, msg: &str) -> Result<(), LogError> {
        self.log(LogLevel::Warn, msg, None)
    }

    /// 快捷方法 - 信息日志
    pub fn info(&self, msg: &str) -> Result<(), LogError> {
        self.log(LogLevel::Info, msg, None)
    }

    /// 快捷方法 - 请求日志
    pub fn request(&self, msg: &str, meta: LogMeta) -> Result<(), LogError> {
        self.log(LogLevel::Request, msg, Some(meta))
    }

    /// 快捷方法 - 更新日志
    pub fn update(&self, msg: &str, meta: LogMeta) -> Result<(), LogError> {
        self.log(LogLevel::Update, msg, Some(meta))
    }

    /// 快捷方法 - 下载日志
    pub fn download(&self, msg: &str, meta: LogMeta) -> Result<(), LogError> {
        self.log(LogLevel::Download, msg, Some(meta))
    }

    /// 读取日志
    pub fn read_logs(
        &self,
        level_filter: Option<LogLevel>,
        max_lines: Option<usize>,
    ) -> Result<Vec<String>, LogError> {
        let file = match File::open(&self.log_path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(LogError::NotFound),
            Err(e) => return Err(LogError::Io(e)),
        };
        let reader = io::BufReader::new(file);
        let mut lines = Vec::new();

        for line in reader.lines() {
            let line = line?;

            if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(&line) {
                if let Some(filter) = level_filter {
                    let level_str = match filter {
                        LogLevel::Error => "ERROR",
                        LogLevel::Warn => "WARN",
                        LogLevel::Info => "INFO",
                        LogLevel::Critical => "CRITICAL",
                        LogLevel::Request => "REQUEST",
                        LogLevel::Update => "UPDATE",
                        LogLevel::Download => "DOWNLOAD",
                    };
                    // 检查并执行日志轮转
                    if json_value["level"] != level_str {
                        continue;
                    }
                }
                lines.push(line);
            } else {
                lines.push(line);
            }

            if let Some(max) = max_lines {
                if lines.len() >= max {
                    break;
                }
            }
        }

        Ok(lines)
    }
    fn rotate_log_if_needed(&self) -> std::io::Result<()> {
        // 检查文件是否存在和大小
        let _metadata = match fs::metadata(&self.log_path) {
            Ok(m) if m.len() <= 1_000_000 => return Ok(()),
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                return Err(io::Error::new(
                    e.kind(),
                    format!("无法获取日志文件元数据: {}", e),
                ))
            }
        };

        let temp_path = self.log_path.with_extension("tmp");
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let archive_path = self.log_path.with_extension(format!("{}.gz", timestamp));

        // 1. 直接压缩当前日志文件(不保留内存副本)
        let mut src_file = File::open(&self.log_path)?;
        let mut encoder = GzEncoder::new(File::create(&archive_path)?, Compression::default());
        io::copy(&mut src_file, &mut encoder)?;
        encoder.finish()?;

        // 2. 使用tail命令保留最后100行(避免内存中保存全部行)
        #[cfg(unix)]
        {
            use std::process::Command;
            let output = Command::new("tail")
                .arg("-n100")
                .arg(&self.log_path)
                .output()?;

            if !output.status.success() {
                fs::remove_file(&archive_path).ok();
                return Err(io::Error::new(io::ErrorKind::Other, "tail命令执行失败"));
            }
            fs::write(&temp_path, output.stdout)?;
        }

        // 3. 原子性替换文件
        fs::rename(&temp_path, &self.log_path).map_err(|e| {
            fs::remove_file(&temp_path).ok();
            io::Error::new(e.kind(), format!("替换日志文件失败: {}", e))
        })
    }
}
