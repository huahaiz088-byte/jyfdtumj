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

use serde::{Deserialize, Serialize};
use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MonitorError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Failed to get system info: {0}")]
    #[allow(dead_code)]
    SysInfoError(String),
}

/// 系统资源监控数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    /// CPU使用率百分比
    pub cpu_usage: f32,
    /// CPU核心数
    pub cpu_cores: u32,
    /// 系统内存总量(GB)
    pub memory_total_gb: f32,
    /// 系统已用内存(GB)
    pub memory_used_gb: f32,
    /// 系统内存使用率百分比
    pub memory_usage: f32,
    /// 磁盘总空间(GB)
    pub disk_total_gb: f32,
    /// 磁盘已用空间(GB)
    pub disk_used_gb: f32,
    /// 磁盘使用率百分比
    pub disk_usage: f32,
    /// 当前进程内存占用(MB)
    pub process_memory_mb: f32,
}

#[cfg(target_os = "windows")]
pub fn get_system_metrics(_storage_path: &str) -> Result<SystemMetrics, MonitorError> {
    // Windows环境下直接返回全0的伪数据
    Ok(SystemMetrics {
        cpu_usage: 0.0,
        cpu_cores: 0,
        memory_total_gb: 0.0,
        memory_used_gb: 0.0,
        memory_usage: 0.0,
        disk_total_gb: 0.0,
        disk_used_gb: 0.0,
        disk_usage: 0.0,
        process_memory_mb: 0.0,
    })
}

#[cfg(target_os = "linux")]
pub fn get_system_metrics(storage_path: &str) -> Result<SystemMetrics, MonitorError> {
    use std::fs;
    use std::time::{Duration, Instant};

    // 获取内存信息
    let meminfo = fs::read_to_string("/proc/meminfo")?;
    let mut mem_total: u64 = 0;
    let mut mem_free: u64 = 0;

    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            mem_total = line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
        } else if line.starts_with("MemAvailable:") {
            mem_free = line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
        }
    }

    let mem_used = mem_total - mem_free;
    let mem_usage = (mem_used as f32 / mem_total as f32) * 100.0;

    // 获取CPU信息
    let cpuinfo = fs::read_to_string("/proc/cpuinfo")?;
    let cpu_cores = cpuinfo.matches("processor").count() as u32;

    // 计算CPU使用率
    let stat1 = fs::read_to_string("/proc/stat")?;
    let first_line = stat1
        .lines()
        .next()
        .ok_or(MonitorError::SysInfoError("No CPU data".to_string()))?;
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 5 {
        return Err(MonitorError::SysInfoError("Invalid CPU data".to_string()));
    }

    let user: u64 = parts[1].parse().unwrap_or(0);
    let nice: u64 = parts[2].parse().unwrap_or(0);
    let system: u64 = parts[3].parse().unwrap_or(0);
    let idle: u64 = parts[4].parse().unwrap_or(0);
    let total_jiffies = user + nice + system + idle;

    // 等待100ms后再次采样
    std::thread::sleep(Duration::from_millis(100));
    let stat2 = fs::read_to_string("/proc/stat")?;
    let first_line2 = stat2
        .lines()
        .next()
        .ok_or(MonitorError::SysInfoError("No CPU data".to_string()))?;
    let parts2: Vec<&str> = first_line2.split_whitespace().collect();
    if parts2.len() < 5 {
        return Err(MonitorError::SysInfoError("Invalid CPU data".to_string()));
    }

    let user2: u64 = parts2[1].parse().unwrap_or(0);
    let nice2: u64 = parts2[2].parse().unwrap_or(0);
    let system2: u64 = parts2[3].parse().unwrap_or(0);
    let idle2: u64 = parts2[4].parse().unwrap_or(0);
    let total_jiffies2 = user2 + nice2 + system2 + idle2;

    let total_diff = total_jiffies2 - total_jiffies;
    let idle_diff = idle2 - idle;
    let cpu_usage = if total_diff > 0 {
        (1.0 - (idle_diff as f32 / total_diff as f32)) * 100.0
    } else {
        0.0
    };

    // 获取当前进程内存占用
    let status = fs::read_to_string(format!("/proc/{}/status", std::process::id()))?;
    let process_memory = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
        * 1024; // KB to bytes

    // 获取磁盘信息
    let disk = unsafe {
        let mut stat: libc::statvfs = std::mem::zeroed();
        let path = std::ffi::CString::new(storage_path)
            .map_err(|e| MonitorError::Io(io::Error::new(io::ErrorKind::InvalidInput, e)))?;
        if libc::statvfs(path.as_ptr(), &mut stat) != 0 {
            return Err(MonitorError::Io(io::Error::last_os_error()));
        }
        stat
    };
    // 安全计算磁盘空间，防止溢出
    let disk_total = disk
        .f_blocks
        .checked_mul(disk.f_frsize as u64)
        .unwrap_or(u64::MAX);
    let disk_used = disk
        .f_blocks
        .checked_sub(disk.f_bfree)
        .and_then(|blocks| blocks.checked_mul(disk.f_frsize as u64))
        .unwrap_or(u64::MAX);
    let disk_usage = if disk_total > 0 {
        (disk_used as f64 / disk_total as f64) * 100.0
    } else {
        0.0
    } as f32;

    // 安全计算内存和磁盘空间，防止溢出
    let memory_total_gb = mem_total
        .checked_mul(1024)
        .map(|bytes| bytes as f32 / (1024.0 * 1024.0 * 1024.0))
        .unwrap_or(f32::MAX);

    let memory_used_gb = mem_used
        .checked_mul(1024)
        .map(|bytes| bytes as f32 / (1024.0 * 1024.0 * 1024.0))
        .unwrap_or(f32::MAX);

    let disk_total_gb = disk_total as f64 / (1024.0 * 1024.0 * 1024.0);
    let disk_used_gb = disk_used as f64 / (1024.0 * 1024.0 * 1024.0);

    Ok(SystemMetrics {
        cpu_usage,
        cpu_cores,
        memory_total_gb,
        memory_used_gb,
        memory_usage: mem_usage,
        disk_total_gb: disk_total_gb as f32,
        disk_used_gb: disk_used_gb as f32,
        disk_usage,
        process_memory_mb: process_memory as f32 / (1024.0 * 1024.0),
    })
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn get_system_metrics(_storage_path: &str) -> Result<SystemMetrics, MonitorError> {
    #[cfg(target_arch = "wasm32")]
    return Err(MonitorError::SysInfoError(
        "System monitoring not available in browser".to_string(),
    ));

    Err(MonitorError::SysInfoError(
        "System monitoring not supported on this platform".to_string(),
    ))
}
