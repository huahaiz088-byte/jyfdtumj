# 配置文件说明

## config.json 配置项说明

### 服务器配置 (server)
- `port`: 服务器监听端口号 (默认: 3008)
- `uploadTimeoutMs`: 文件上传超时时间(毫秒) (默认: 120000)
- `maxFileSize`: 最大允许上传文件大小(字节) (默认: 52428800 = 50MB)

### 路径配置 (paths)
- `logFile`: 日志文件路径 (相对api目录)
- `projectsDir`: 项目存储目录 
- `uploadPage`: 上传页面路径
- `logPage`: 日志查看页面路径

### 日志配置 (logging)
- `maxFiles`: 保留的日志备份文件数量 (默认: 3)
- `maxSize`: 单个日志文件最大大小(字节) (默认: 1048576 = 1MB)

## 配置示例
```json
{
  "server": {
    "port": 3008,
    "uploadTimeoutMs": 120000,
    "maxFileSize": 52428800
  },
  "paths": {
    "logFile": "./logs/server.log",
    "projectsDir": "./projects",
    "uploadPage": "./upload.html",
    "logPage": "./logs.html"
  },
  "logging": {
    "maxFiles": 3,
    "maxSize": 1048576
  }
}
```

## 注意事项
1. 修改配置后需要重启服务生效
2. 路径使用相对路径时基于api目录
3. 文件大小单位为字节