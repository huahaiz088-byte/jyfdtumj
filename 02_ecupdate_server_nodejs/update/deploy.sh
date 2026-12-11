#!/bin/bash
# EasyClick Auto Deploy Script for Ubuntu
set -e

PROJECT_DIR="/opt/easyclick"
LOG_DIR="/var/log/easyclick"

echo "=== 开始部署EasyClick更新服务 ==="

# 1. 安装依赖
echo "[1/5] 安装系统依赖..."
sudo apt update
sudo apt install -y curl git

# 2. 安装Node.js
if ! command -v node &> /dev/null; then
    echo "[2/5] 安装Node.js..."
    curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash -
    sudo apt install -y nodejs
fi

# 3. 安装PM2
if ! command -v pm2 &> /dev/null; then
    echo "[3/5] 安装PM2..."
    sudo npm install -g pm2
fi

# 4. 准备项目目录
echo "[4/5] 设置项目环境..."
sudo mkdir -p $PROJECT_DIR $LOG_DIR
sudo chown -R $USER:$USER $PROJECT_DIR $LOG_DIR

# 复制项目文件（假设当前目录是项目目录）
cp -r . $PROJECT_DIR
cd $PROJECT_DIR

# 5. 安装依赖并启动
echo "[5/5] 启动服务..."
npm install
pm2 start api/server.js --name "easyclick-update" --watch
pm2 save

# 设置开机启动
sudo pm2 startup ubuntu -u $USER --hp /home/$USER

# 可选：安装和配置Nginx
read -p "是否安装Nginx做反向代理？(y/n) " nginx_choice
if [[ $nginx_choice =~ ^[Yy]$ ]]; then
    sudo apt install -y nginx
    sudo bash -c 'cat > /etc/nginx/sites-available/easyclick <<EOF
server {
    listen 80;
    server_name _;

    location / {
        proxy_pass http://localhost:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade \$http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host \$host;
    }
}
EOF'
    sudo ln -s /etc/nginx/sites-available/easyclick /etc/nginx/sites-enabled/
    sudo nginx -t && sudo systemctl restart nginx
fi

echo "=== 部署完成 ==="
echo "服务状态: pm2 list"
echo "查看日志: pm2 logs"
echo "访问地址: http://localhost"
echo "项目目录: $PROJECT_DIR"