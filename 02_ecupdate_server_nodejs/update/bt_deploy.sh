#!/bin/bash
# EasyClick 宝塔面板部署脚本
echo "======================================"
echo " EasyClick 热更新服务 - 宝塔面板部署方案"
echo "======================================"

echo "1. 请确保已安装宝塔面板并登录"
echo "2. 在宝塔面板中完成以下操作："

cat <<EOF

=== 宝塔面板配置步骤 ===

1. 创建网站：
   - 域名: 填写您的域名或IP
   - 根目录: /www/wwwroot/easyclick
   - PHP版本: 选择"纯静态"

2. 安装Node.js环境：
   - 进入"软件商店"
   - 搜索安装"PM2管理器"
   - 安装Node.js最新LTS版本

3. 上传项目文件：
   - 将项目文件上传到 /www/wwwroot/easyclick
   - 确保包含以下文件：
     - api/server.js
     - api/upload.html

4. 配置PM2：
   - 打开"PM2管理器"
   - 添加新项目：
     - 项目路径: /www/wwwroot/easyclick/api/server.js
     - 项目名称: easyclick-update
     - 启动模式: fork
     - 监听端口: 3000

5. 配置反向代理：
   - 进入网站设置 → "反向代理"
   - 添加代理：
     - 目标URL: http://127.0.0.1:3000
     - 代理名称: easyclick_api

6. 设置防火墙：
   - 放行端口: 3000 (Node.js) 和 80/443 (Web)

7. 配置完成后访问：
   - 上传页面: http://您的域名/upload.html
   - 更新接口: http://您的域名/update

=== 常用命令 ===
# 查看PM2日志
bt logs /www/server/pm2/logs/easyclick-update-error.log

# 重启服务
bt restart pm2

# 查看网站日志
bt logs /www/wwwlogs/easyclick_error.log
EOF

echo "======================================"
echo "宝塔面板部署指南已生成"
echo "请按照上述步骤操作"
echo "======================================"