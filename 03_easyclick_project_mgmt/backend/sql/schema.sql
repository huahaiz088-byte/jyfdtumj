-- ============================================
-- 轻量级项目管理系统数据库设计
-- 数据库: MySQL 5.7
-- ============================================

-- 创建数据库
CREATE DATABASE IF NOT EXISTS `ecmanager` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

-- 使用数据库
USE `ecmanager`;

-- 项目表
CREATE TABLE `projects` (
  `id` char(36) NOT NULL PRIMARY KEY COMMENT '项目ID(UUID)',
  `name` varchar(255) NOT NULL COMMENT '项目名称',
  `platform` enum('android','ios') NOT NULL COMMENT '所属平台(安卓或iOS)',
  `progress` decimal(5,2) DEFAULT '0.00' COMMENT '项目进度(0-100)',
  `status` enum('进行','暂停','维护','结束') NOT NULL DEFAULT '进行' COMMENT '项目状态:进行(新建默认)、暂停、维护(上传第一次.iec文件后自动变为维护)、结束(可手动修改)',
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间'
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='项目表';

-- 热更新表
CREATE TABLE `hot_updates` (
  `id` char(36) NOT NULL PRIMARY KEY COMMENT '热更新ID(UUID)',
  `project_id` char(36) NOT NULL COMMENT '关联项目ID(UUID)',
  `version` varchar(20) NOT NULL COMMENT '语义化版本号',
  `file_path` varchar(512) NOT NULL COMMENT '相对项目根目录的路径',
  `is_enabled` boolean NOT NULL DEFAULT FALSE COMMENT '是否为启用版本',
  `dialog` boolean NOT NULL DEFAULT TRUE COMMENT '是否显示更新提示对话框',
  `msg` varchar(1000) DEFAULT NULL COMMENT '更新说明',
  `force` boolean NOT NULL DEFAULT FALSE COMMENT '是否强制更新',
  `md5` varchar(32) DEFAULT NULL COMMENT '文件MD5校验值',
  `download_timeout` int NOT NULL DEFAULT 60 COMMENT '下载超时时间(秒)',
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='热更新表';

-- 注意:每个项目只能有一个启用版本(is_enabled=TRUE),需在应用层控制唯一性

-- Bug表
CREATE TABLE `bugs` (
  `id` char(36) NOT NULL PRIMARY KEY COMMENT 'Bug ID(UUID)',
  `project_id` char(36) NOT NULL COMMENT '关联项目ID(UUID)',
  `title` varchar(255) NOT NULL COMMENT 'Bug标题',
  `description` text DEFAULT NULL COMMENT 'Bug详细描述',
  `file_path` varchar(512) DEFAULT NULL COMMENT '相对项目根目录的路径',
  `status` enum('New','Fixed','Rejected') NOT NULL DEFAULT 'New' COMMENT 'Bug状态',
  `priority` enum('High','Medium','Low') NOT NULL DEFAULT 'Medium' COMMENT 'Bug优先级',
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='Bug表';

-- 资源表
CREATE TABLE `resources` (
  `id` char(36) NOT NULL PRIMARY KEY COMMENT '资源ID(UUID)',
  `project_id` char(36) NOT NULL COMMENT '关联项目ID(UUID)',
  `file_name` varchar(255) NOT NULL COMMENT '文件名称',
  `file_type` varchar(50) NOT NULL COMMENT '文件类型(如png、jpg、js、pdf等)',
  `file_path` varchar(512) NOT NULL COMMENT '相对项目根目录的路径',
  `file_size` bigint NOT NULL DEFAULT 0 COMMENT '文件大小(字节)',
  `uploaded_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '上传时间',
  FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='资源表';

-- 操作历史记录表(记录前端的增删改操作,不记录查询)
CREATE TABLE `operation_history` (
  `id` char(36) NOT NULL PRIMARY KEY COMMENT '历史记录ID(UUID)',
  `project_id` char(36) NOT NULL COMMENT '关联项目ID(UUID)',
  `operation_type` enum('create','upload','delete','modify','enable','disable') NOT NULL COMMENT '操作类型(增删改)',
  `resource_type` enum('project','bug','resource','update') NOT NULL COMMENT '资源类型',
  `resource_id` char(36) DEFAULT NULL COMMENT '资源ID(UUID)',
  `resource_name` varchar(255) NOT NULL COMMENT '资源名称(用于显示)',
  `operator` varchar(100) NOT NULL COMMENT '操作人(从前端传递)',
  `details` json DEFAULT NULL COMMENT '操作详情(JSON格式)',
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
  FOREIGN KEY (`project_id`) REFERENCES `projects` (`id`) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='操作历史记录表';

-- 为操作历史记录添加索引,提升查询性能
CREATE INDEX idx_project_history ON `operation_history` (`project_id`, `created_at` DESC);
CREATE INDEX idx_resource_history ON `operation_history` (`resource_type`, `resource_id`);
CREATE INDEX idx_operator ON `operation_history` (`operator`, `created_at` DESC);

-- 为热更新表添加索引
CREATE INDEX idx_project_updates ON `hot_updates` (`project_id`, `is_enabled`);
CREATE INDEX idx_version ON `hot_updates` (`version`);

-- 为Bug表添加索引
CREATE INDEX idx_project_bugs ON `bugs` (`project_id`, `status`);
CREATE INDEX idx_bug_priority ON `bugs` (`priority`);

-- 为资源表添加索引
CREATE INDEX idx_project_resources ON `resources` (`project_id`, `file_type`);
