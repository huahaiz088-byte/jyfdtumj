/*!
 * EasyClick 项目热更新系统 - 服务器端 [RUST重构优化版]
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 主程序入口 - 负责初始化并启动HTTP服务
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use super::DownloadError;
use crate::server::AppState;
use crate::storage::download::validator::DownloadValidation;
use actix_files::NamedFile;
use actix_web::web::Data;
use std::io::Write;
use std::path::PathBuf;
use tokio::io::AsyncReadExt; // 提供write方法

pub async fn process_download(
    validation: DownloadValidation,
    _data: &Data<AppState>,
) -> Result<NamedFile, DownloadError> {
    // 规范化路径并验证安全性
    let mut file_path = PathBuf::from(&validation.file_path);
    file_path = file_path
        .canonicalize()
        .map_err(|_| DownloadError::NotFound)?;

    // 验证路径是否在项目目录内
    let projects_dir = validation
        .projects_dir
        .canonicalize()
        .map_err(|_| DownloadError::NotFound)?;

    if !file_path.starts_with(&projects_dir) {
        return Err(DownloadError::NotFound);
    }
    if !file_path.exists() {
        return Err(DownloadError::NotFound);
    }

    if let Some(expected_md5) = &validation.expected_md5 {
        // 流式计算MD5（避免全量读取）
        let actual_md5 = {
            let mut hasher = md5::Context::new();
            let mut file = tokio::fs::File::open(&file_path).await?;
            let mut buffer = [0; 8192]; // 8KB缓冲区

            loop {
                let n = file.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }
                hasher.write_all(&buffer[..n])?;
            }

            format!("{:x}", hasher.compute())
        };

        if actual_md5 != *expected_md5 {
            return Err(DownloadError::HashMismatch);
        }
    }

    NamedFile::open(&file_path).map_err(|_| DownloadError::FileAccessError)
}
