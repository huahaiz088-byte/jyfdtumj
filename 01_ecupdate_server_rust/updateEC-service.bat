@echo off
chcp 65001 >nul
if "%1"=="start" goto start
if "%1"=="stop" goto stop
if "%1"=="restart" goto restart
if "%1"=="status" goto status
if "%1"=="help" goto help
echo Usage: %~nx0 [start|stop|restart|status|help] / 用法: %~nx0 [start|stop|restart|status|help]
goto end

:start
powershell -Command "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Start-Process -FilePath '.\updateEC.exe' -WindowStyle Hidden"
echo Service started / 服务已启动
goto end

:stop
taskkill /f /im updateEC.exe >nul 2>&1
echo Service stopped / 服务已停止
goto end

:restart
taskkill /f /im updateEC.exe >nul 2>&1
timeout /t 2 /nobreak >nul
powershell -Command "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Start-Process -FilePath '.\updateEC.exe' -WindowStyle Hidden"
echo Service restarted / 服务已重启
goto end

:status
tasklist | findstr updateEC
if errorlevel 1 (
    echo Service not running / 服务未运行
) else (
    echo Service is running / 服务正在运行
)
goto end

:help
echo UpdateEC Service Manager / UpdateEC 服务管理器
echo Usage: %~nx0 [command] / 用法: %~nx0 [命令]
echo Commands / 命令:
echo   start    - Start service / 启动服务
echo   stop     - Stop service / 停止服务
echo   restart  - Restart service / 重启服务
echo   status   - Show service status / 查看服务状态
echo   help     - Show this help / 显示此帮助
goto end

:end