# EC Project Manager

> 一个基于Rust和Vue3的轻量级项目管理系统，支持项目管理、热更新管理、Bug跟踪、资源管理和操作历史记录。

## 项目简介

EC Project Manager是一个功能完善的项目管理系统，专为移动应用开发团队设计，提供项目全生命周期管理能力。系统采用前后端分离架构，后端使用Rust高性能异步框架Salvo，前端使用Vue3 + TypeScript + Element Plus，数据库采用MySQL。
这是一个开源的学习项目,不提供编译的可执行程序,自行编译,如需帮助可提供有偿服务。

## 图例
![输入图片说明](doc/3.png)
![输入图片说明](doc/a.png)
![输入图片说明](doc/e.png)
![输入图片说明](doc/q.png)
![输入图片说明](doc/r.png)
![输入图片说明](doc/t.png)
![输入图片说明](doc/w.png)

## 核心功能

- **项目管理**：创建、编辑、删除项目，支持Android/iOS平台，自动计算项目进度
- **热更新管理**：.iec文件上传、版本管理、更新检查、强制更新配置
- **Bug跟踪**：Bug提交、状态流转（New/Fixed/Rejected）、优先级管理、附件上传
- **资源管理**：多文件上传、文件类型识别、APK二维码下载
- **操作历史**：完整的操作日志记录，支持多维度筛选
- **数据统计**：实时统计项目、Bug、热更新、资源数据

## 技术栈

### 后端
- **语言**：Rust 1.70+
- **Web框架**：Salvo（异步I/O优化）
- **ORM**：SQLx
- **数据库**：MySQL 5.7+
- **编译目标**：原生二进制（无需Docker）

### 前端
- **框架**：Vue 3.4+
- **语言**：TypeScript 5.3+
- **UI库**：Element Plus 2.5+
- **构建工具**：Vite 5.0+
- **状态管理**：Pinia 2.1+
- **HTTP客户端**：Axios 1.6+

## 项目结构

```
ecProjectManager/
├── backend/                 # Rust后端
│   ├── src/
│   │   ├── api/          # 路由定义
│   │   ├── handlers/      # 请求处理器
│   │   ├── services/      # 业务逻辑
│   │   ├── models/        # 数据模型
│   │   ├── utils/         # 工具函数
│   │   └── config/       # 配置管理
│   ├── Cargo.toml
│   └── .env
├── frontend/               # Vue3前端
│   ├── src/
│   │   ├── api/          # API封装
│   │   ├── views/        # 页面组件
│   │   ├── types/        # TypeScript类型定义
│   │   ├── config/       # 前端配置
│   │   ├── router/       # 路由配置
│   │   └── stores/       # 状态管理
│   ├── package.json
│   ├── vite.config.ts
│   └── .env
└── README.md
```

## 快速开始

### 环境要求

- Rust 1.70+
- Node.js 18+
- MySQL 5.7+
- npm 9+

### 数据库初始化

1. 创建数据库和表结构：

```bash
# 使用MySQL客户端执行SQL脚本
mysql -u root -p < backend/sql/schema.sql
```

或手动执行SQL脚本：

```sql
-- 创建数据库
CREATE DATABASE IF NOT EXISTS `ecmanager` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;

-- 使用数据库
USE `ecmanager`;

-- 执行schema.sql中的所有表创建语句
```

2. 数据库表说明：
   - `projects` - 项目表
   - `hot_updates` - 热更新表
   - `bugs` - Bug跟踪表
   - `resources` - 资源管理表
   - `operation_history` - 操作历史记录表

### 后端编译和运行

```bash
cd backend
cp .env.example .env
# 编辑.env配置数据库连接
cargo build --release
./target/release/ecProjectManager.exe
```

### 前端编译和运行

```bash
cd frontend
npm install
npm run dev
```

访问地址：http://localhost:5173

### 环境配置

#### 后端配置

创建`backend/.env`文件：

```env
DATABASE_URL=mysql://username:password@localhost:3306/ecmanager
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
PROJECTS_DIR=projects
```

#### 前端配置

创建`frontend/.env`文件：

```env
VITE_API_BASE_URL=http://192.168.2.4:8080/api
```

## 部署说明

### 后端部署

```bash
cd backend
cargo build --release
# 将target/release/ecProjectManager.exe部署到服务器
```

### 前端部署

```bash
cd frontend
npm run build
# 将dist目录部署到Web服务器
```

### nginx配置示例

```nginx
server {
    listen 80;
    server_name your-domain.com;

    # 前端
    location / {
        root /path/to/frontend/dist;
        try_files $uri $uri/ /index.html;
        index index.html;
    }

    # 后端API代理
    location /api/ {
        proxy_pass http://localhost:8080/api/;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

### 系统服务配置

使用systemd管理后端服务：

```ini
[Unit]
Description=EC Project Manager Backend
After=network.target

[Service]
Type=simple
User=www-data
WorkingDirectory=/path/to/backend
ExecStart=/path/to/backend/target/release/ecProjectManager
Restart=always

[Install]
WantedBy=multi-user.target
```

## 许可证

本项目采用 [MIT License](LICENSE) 开源。

## 联系方式

- **作者**：老鬼 <1156346325@qq.com>
- **官网**：https://junjie.laoguicom.top
- **开源地址**：https://gitee.com/Mr_laogui/easy-click-project-management

---

**注意**：本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
