# EasyClick 宝塔面板部署指南

## 1. 快速部署

### 创建并配置项目
1. 宝塔面板 → 网站 → Node项目 → 添加项目
2. 填写：
   - 名称：easyclick-update
   - 路径：/www/wwwroot/easyclick/api
   - 启动文件：server.js
   - 端口：3000
   - 用户：www
   - Node版本：16+
3. 勾选"开机自启"

### 安装依赖
1. 项目页面 → 模块管理 → 安装：
   - formidable
   - express
   - multer
2. 终端执行：
```bash
npm install pm2 -g
pm2 restart easyclick-update
```

## 2. 访问服务
- 上传页面：http://你的服务器IP:3000/upload.html
- 日志页面：http://你的服务器IP:3000/logs.html
- API接口：http://你的服务器IP:3000/update?project=项目名
- 文件下载：http://你的服务器IP:3000/download/文件名.iec

## 3. 本地配置示例
在项目根目录创建`update.json`：
```json
{
  "update_url": "http://你的服务器IP:3000/update?project=项目名",
  "version": "1.0.0"
}
```

## 4. 常见问题

### 权限问题
```bash
chown -R www:www /www/wwwroot/easyclick/api/node_modules
```

### 安装缓慢
```bash
npm config set registry https://registry.npmmirror.com
```

> **环境要求**：宝塔7.7+、Node.js 16+、1GB+内存