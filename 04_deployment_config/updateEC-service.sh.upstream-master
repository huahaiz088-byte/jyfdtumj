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
        echo -e "\n端口监听:"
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