/*! 
  * EC Project Manager - 路径管理工具模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 负责项目文件路径管理
  *  - 管理项目根目录
  *  - 管理热更新文件目录
  *  - 管理Bug附件目录
  *  - 管理资源文件目录
  *  - 提供文件路径生成方法
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use std::path::{Path, PathBuf};

pub struct ProjectPaths;

impl ProjectPaths {
    fn base_dir() -> &'static str {
        &crate::config::CONFIG.storage.base_dir
    }

    pub fn root(project_id: &str) -> PathBuf {
        Path::new(Self::base_dir()).join(project_id)
    }

    pub fn updates(project_id: &str) -> PathBuf {
        Self::root(project_id).join("updates")
    }

    pub fn bugs(project_id: &str) -> PathBuf {
        Self::root(project_id).join("bugs")
    }

    pub fn resources(project_id: &str) -> PathBuf {
        Self::root(project_id).join("resources")
    }

    pub fn update_file(project_id: &str, version: &str) -> PathBuf {
        Self::updates(project_id).join(format!("{}.iec", version))
    }

    pub fn bug_file(project_id: &str, file_name: &str) -> PathBuf {
        Self::bugs(project_id).join(file_name)
    }

    pub fn resource_file(project_id: &str, file_name: &str) -> PathBuf {
        Self::resources(project_id).join(file_name)
    }
}
