use super::FileStorage;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn test_file_roundtrip() -> std::io::Result<()> {
    let dir = tempdir()?;
    let content = b"test content";
    
    // 写入测试
    let (path, hash) = FileStorage::save_version_file("proj", "v1", content, dir.path())?;
    
    // 读取验证
    let read_path = FileStorage::get_version_file("proj", "v1", dir.path())?;
    assert_eq!(path, read_path);
    assert_eq!(std::fs::read(read_path)?, content);
    
    Ok(())
}

#[test]
fn test_version_override() -> std::io::Result<()> {
    let dir = tempdir()?;
    let base = dir.path();
    
    // 首次写入
    FileStorage::save_version_file("proj", "v1", b"v1-old", base)?;
    
    // 覆盖写入
    let (_, new_hash) = FileStorage::save_version_file("proj", "v1", b"v1-new", base)?;
    
    // 验证内容更新
    let path = FileStorage::get_version_file("proj", "v1", base)?;
    assert_eq!(std::fs::read(path)?, b"v1-new");
    
    // 检查备份目录是否存在
    let backup_dir = base.join("backups").join("proj");
    assert!(backup_dir.exists());
    
    Ok(())
}