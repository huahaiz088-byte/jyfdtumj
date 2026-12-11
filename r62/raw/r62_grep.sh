#!/bin/sh
# R62 可复现搜索集（在仓库根目录执行： busybox.exe sh r62_grep.sh <repo_root>）
R="${1:-.}"
echo "== 命令执行原语 =="
grep -rn --include=*.rs --include=*.js -E "Command::new|child_process|execFile|spawn\(|exec\(" "$R" | grep -v /static/
echo "== 文件系统危险汇点 =="
grep -rn --include=*.rs -E "fs::write|remove_dir_all|remove_file|File::create|canonicalize|symlink" "$R" | grep -v /static/
echo "== root 消费点 =="
grep -rn -iE "systemctl|crontab|cron\.d|sudo|auth-push|push_gateway" "$R" --include=*.rs --include=*.js --include=*.sh
echo "== 解包/执行 =="
grep -rn -iE "unzip|extract|zip::|tar -" "$R" --include=*.rs --include=*.js
echo "== 认证中间件 =="
grep -rn -E "\.wrap\(|\.hoop\(|allow_origin" "$R" --include=*.rs
echo "== 路径拼接 =="
grep -rn -E "\.join\(|with_extension\(" "$R" --include=*.rs | grep -v /static/
