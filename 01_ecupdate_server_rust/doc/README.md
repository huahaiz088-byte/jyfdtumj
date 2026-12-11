# EasyClick 项目热更新系统 (RUST重构版)

## 项目概述
EasyClick 项目热更新系统是一个基于Rust重构的高效热更新管理系统，用于管理EasyClick项目的版本更新和发布。

## 功能特性
- 文件上传和版本管理
- 实时日志监控
- 系统资源监控
- 版本回滚功能
- 自动清理旧版本
- 昼夜模式切换

## 系统架构
```
updateEC
├── api                  # 项目存储基础目录
│   ├── logs            # 日志存储目录
│   │   └── server.log  # 服务器运行日志文件
│   └── projects        # 项目存储目录
│       ├── [project]   # 项目存储目录
│       │   └── [version].iec  # 项目热更新文件
│       └── [project].json # 项目配置文件
├── doc                 # 文档目录
├── src                 # 源代码目录
│   ├── config          # 配置管理模块
│   ├── storage         # 存储管理模块
│   │   ├── download    # 下载文件存储
│   │   ├── meta        # 元数据存储
│   │   ├── update      # 更新文件存储
│   │   ├── upload      # 上传文件存储
│   │   └── version     # 版本管理数据
│   └── utils           # 工具类模块
└── static              # 静态资源目录
    ├── image           # 图片资源目录
    │   └── logo.png    # 系统Logo图片
    ├── js              # JavaScript文件目录
    │   └── crypto-js.min.js  # 加密算法库
    ├── upload.html     # 文件上传页面
    ├── version-manager.html  # 版本管理页面
    └── logs.html      # 日志查看页面
```

## 使用说明
1. 访问 `/static/upload.html` 上传新版本
2. 访问 `/static/logs.html` 查看系统日志
3. 访问 `/static/version-manager.html` 管理项目版本

## 配置文件说明 (config.toml)

```toml
[server]
port = 3008           # 服务监听端口
workers = 8            # 工作线程数
upload_timeout_ms = 300000  # 上传超时时间(毫秒)
max_file_size = 52428800    # 最大文件大小(字节)

[paths]
base_dir = "api"       # 基础目录
projects_dir = "projects"  # 项目存储目录
log_file = "server.log"    # 日志文件名
logs_dir = "logs"       # 日志目录

[logging]
max_files = 3          # 保留的日志文件数
max_size = 1048576     # 单个日志文件最大大小(字节)

# 可选数据库配置
#[database]
#url = "sqlite:./data/updateEC.db"  # SQLite连接字符串
# 或使用MySQL: "mysql://user:password@localhost:3306/updateEC"

# 可选安全配置
#[security]
#allowed_origins = ["http://localhost:3000"]  # 允许的跨域来源
```

## 部署指南 (宝塔面板)

### 1. 环境准备
1. 安装宝塔面板：
```bash
wget -O install.sh http://download.bt.cn/install/install-ubuntu_6.0.sh && sudo bash install.sh
```

2. 安装必要软件：
   - Nginx 1.20+


### 2. 前端静态资源部署
1. 将`static`目录上传到`/www/wwwroot/your_domain/static`
2. 配置Nginx静态资源缓存：
```nginx
location /static {
    alias /www/wwwroot/your_domain/static;
    expires 30d;
    add_header Cache-Control "public";
}
```

### 3. 后端API服务部署
1. 编译Rust后端：
```bash
cargo build --release
```

2. 使用服务管理脚本：
```bash
# 将updateEC-service.sh脚本复制到系统目录
sudo cp updateEC-service.sh /usr/local/bin/updateEC-service
sudo chmod +x /usr/local/bin/updateEC-service

# 使用脚本管理服务
updateEC-service start   # 启动服务
updateEC-service stop    # 停止服务
updateEC-service restart # 重启服务
updateEC-service status  # 查看状态
```

服务管理脚本内容 (`updateEC-service.sh`)：
```bash
#!/bin/bash

# UpdateEC 服务管理脚本
APP_NAME="updateEC"
APP_PATH="./updateEC"
PID_FILE="./updateEC.pid"
LOG_FILE="./updateEC.log"

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查应用文件
check_app() {
    if [ ! -f "$APP_PATH" ]; then
        echo -e "${RED}错误: 找不到可执行文件 $APP_PATH${NC}"
        exit 1
    fi
    [ ! -x "$APP_PATH" ] && chmod +x "$APP_PATH"
}

# 获取进程PID
get_pid() {
    if [ -f "$PID_FILE" ]; then
        local pid=$(cat "$PID_FILE" 2>/dev/null)
        # 验证PID是否属于我们的服务
        if [ -n "$pid" ] && ps -p "$pid" -o cmd= | grep -q "$(basename "$APP_PATH")"; then
            echo "$pid"
            return
        fi
    fi
    
    # 精确查找服务进程
    pgrep -f "$(basename "$APP_PATH")" 2>/dev/null | while read -r pid; do
        # 排除编辑器进程和脚本自身
        if ! ps -p "$pid" -o cmd= | grep -qE "pluma|vim|nano|$0"; then
            echo "$pid"
            return
        fi
    done
}

# 启动服务
start_service() {
    check_app
    local pid=$(get_pid)
    
    if [ -n "$pid" ]; then
        echo -e "${YELLOW}服务已在运行 (PID: $pid)${NC}"
        return 0
    fi

    echo -e "${GREEN}启动 $APP_NAME 服务...${NC}"
    nohup "$(realpath "$APP_PATH")" > "$(realpath "$LOG_FILE")" 2>&1 &
    local new_pid=$!
    sleep 1
    
    if kill -0 $new_pid >/dev/null 2>&1; then
        echo $new_pid > "$PID_FILE"
        echo -e "${GREEN}启动成功 (PID: $new_pid)${NC}"
    else
        echo -e "${RED}启动失败${NC}"
        tail -n 10 "$LOG_FILE"
        return 1
    fi
}

# 停止服务
stop_service() {
    local pid=$(get_pid)
    [ -z "$pid" ] && return 0
    
    echo -e "${YELLOW}停止服务 (PID: $pid)...${NC}"
    kill "$pid" && sleep 2
    
    if kill -0 "$pid" >/dev/null 2>&1; then
        kill -9 "$pid"
        sleep 1
    fi
    
    rm -f "$PID_FILE"
    echo -e "${GREEN}服务已停止${NC}"
}

# 查看状态
status_service() {
    local pid=$(get_pid)
    if [ -z "$pid" ]; then
        echo -e "${RED}服务未运行${NC}"
        # 清理可能存在的无效PID文件
        [ -f "$PID_FILE" ] && rm -f "$PID_FILE"
        return 1
    fi
    
    if kill -0 "$pid" >/dev/null 2>&1; then
        echo -e "${GREEN}服务正在运行 (PID: $pid)${NC}"
        ps -p "$pid" -o pid,user,pcpu,pmem,etime,command
        echo -e "
端口监听:"
        netstat -tulpn 2>/dev/null | grep "$pid" || echo "无端口监听"
    else
        echo -e "${RED}服务记录存在但进程未运行${NC}"
        rm -f "$PID_FILE"
    fi
}

# 主逻辑
case "$1" in
    start)   start_service ;;
    stop)    stop_service ;;
    restart) stop_service && sleep 2 && start_service ;;
    status)  status_service ;;
    *)       echo "用法: $0 {start|stop|restart|status}"; exit 1 ;;
esac

exit 0
```

3. 配置Nginx反向代理：
```nginx
 location / {
        proxy_pass http://127.0.0.1:服务端端口/; 
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-Port 服务端端口; 
        proxy_read_timeout 300s;
        proxy_connect_timeout 300s;
        proxy_send_timeout 300s;

    }
```

## API接口说明

### 基础信息
- 基础路径: `/api`
- 默认端口: `3008`
- 请求格式: `application/json`
- 响应格式: `application/json`

### 主要接口

#### 1. 上传文件
- 路径: `POST /api/upload`
- 参数:
  - `file`: 上传的文件
  - `project`: 项目名称
  - `version`: 版本号
- 响应:
```json
{
  "success": true,
  "message": "上传成功",
  "data": {
    "project": "test",
    "version": "1.0.0",
    "file_size": 1024,
    "md5": "d41d8cd98f00b204e9800998ecf8427e"
  }
}
```

#### 2. 获取项目列表
- 路径: `GET /api/projects`
- 响应:
```json
{
  "projects": [
    {
      "name": "test",
      "versions": ["1.0.0", "1.0.1"],
      "current_version": "1.0.1"
    }
  ]
}
```

#### 3. 版本管理
- 路径: `POST /api/version/:project/:version`
- 操作:
  - `set`: 设置当前版本
  - `delete`: 删除指定版本
- 响应:
```json
{
  "success": true,
  "message": "版本1.0.0已设置为当前版本"
}
```

#### 4. 获取日志
- 路径: `GET /api/logs`
- 参数:
  - `level`: 日志级别(可选: error, warn, info, debug)
  - `limit`: 返回条数(默认100)
- 响应:
```json
{
  "logs": [
    {
      "time": "2025-10-10T01:00:00Z",
      "level": "info",
      "message": "服务启动成功"
    }
  ]
}
```

### 4. HTTPS配置
1. 申请SSL证书
2. 配置HTTP自动跳转HTTPS
3. 配置安全的HTTP头

## 开发指南

### Rust开发环境配置
1. 安装Rust工具链：
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

2. 安装必要工具：
```bash
rustup component add rustfmt clippy
cargo install cargo-watch
```

3. 开发依赖：
```bash
# 安装OpenSSL开发包 (Linux)
sudo apt-get install pkg-config libssl-dev
```

### 常用开发命令
```bash
# 启动开发服务器
cargo run --release

# 带热重载的开发模式
cargo watch -x run

# 代码格式化
cargo fmt

# 代码检查
cargo clippy

# 构建发布版本
cargo build --release
```

## 版权信息
© 2025 EasyClick Team  
MIT License  
仓库: https://gitee.com/Mr_laogui/EasyClickupdateIecRust