# 配置说明

## 配置文件

项目支持两种配置方式：

### 1. 使用 `config.toml` 文件（推荐）

复制 `config.example.toml` 为 `config.toml` 并修改配置：

```toml
[server]
host = "127.0.0.1"
port = 8080

[database]
url = "mysql://root:password@localhost:3306/ecmanager"
max_connections = 10

[storage]
base_dir = "projects"
```

### 2. 使用环境变量

如果 `config.toml` 不存在，将使用以下环境变量：

- `SERVER_HOST`: 服务器地址（默认：127.0.0.1）
- `SERVER_PORT`: 服务器端口（默认：8080）
- `DATABASE_URL`: 数据库连接字符串
- `DB_MAX_CONNECTIONS`: 数据库最大连接数（默认：10）
- `STORAGE_BASE_DIR`: 项目文件基础目录（默认：projects）

## 配置项说明

### [server] 服务器配置

- `host`: 服务器监听地址
- `port`: 服务器监听端口

### [database] 数据库配置

- `url`: MySQL 数据库连接字符串
  - 格式：`mysql://用户名:密码@主机:端口/数据库名`
- `max_connections`: 数据库连接池最大连接数

### [storage] 存储配置

- `base_dir`: 项目文件存储的基础目录
  - 相对路径或绝对路径
  - 默认：`projects`

## 示例

### 开发环境配置

```toml
[server]
host = "127.0.0.1"
port = 8080

[database]
url = "mysql://root:password@localhost:3306/ecmanager"
max_connections = 10

[storage]
base_dir = "projects"
```

### 生产环境配置

```toml
[server]
host = "0.0.0.0"
port = 8080

[database]
url = "mysql://user:password@db.example.com:3306/ecmanager"
max_connections = 50

[storage]
base_dir = "/var/lib/ecmanager/projects"
```
