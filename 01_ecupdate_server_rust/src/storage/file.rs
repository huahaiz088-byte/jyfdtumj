use std::fs::{self};
use std::io::{Error, ErrorKind, Result, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use tempfile::NamedTempFile;

/// 原子文件存储服务 - 提供安全的文件基础操作
pub struct FileStorage;

impl FileStorage {
    /// 原子保存文件
    pub fn save_file(path: &Path, content: &[u8]) -> Result<()> {
        // 确保父目录存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let temp_file = NamedTempFile::new_in(path.parent().unwrap_or_else(|| Path::new(".")))?;
        fs::write(temp_file.path(), content)?;

        // 设置权限 (Unix平台)
        #[cfg(unix)]
        {
            let mut perms = temp_file.as_file().metadata()?.permissions();
            perms.set_mode(0o644);
            temp_file.as_file().set_permissions(perms)?;
        }

        temp_file
            .persist(path)
            .map_err(|e| Error::new(ErrorKind::Other, e))?;
        Ok(())
    }

    /// 读取文件内容
    pub fn read_file(path: &Path) -> Result<Vec<u8>> {
        fs::read(path)
    }

    /// 删除文件或目录
    pub fn remove(path: &Path) -> Result<()> {
        if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }

    /// 追加内容到文件（线程安全）
    pub fn append_file(path: &Path, content: &[u8]) -> Result<()> {
        // 确保父目录存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;

        file.write_all(content)?;
        file.sync_all()?;
        Ok(())
    }
}
