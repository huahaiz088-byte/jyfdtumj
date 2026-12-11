#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""重建 r62 目录 SHA256SUMS 并镜像到 Desktop，两端逐文件比对。"""
import os, hashlib, shutil, sys

SRC = r"C:\Users\austin\WorkBuddy\2026-12-07-momo\output\momo\r62"
DST = r"C:\Users\austin\Desktop\新建文件夹 (3)\r62"

def sha(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()

def walk(root):
    out = []
    for dp, dn, fn in os.walk(root):
        for f in fn:
            p = os.path.join(dp, f)
            out.append(os.path.relpath(p, root).replace("\\", "/"))
    return sorted(out)

# 1 重建清单（先算 SRC，再写 SHA256SUMS，避免自指）
files = [f for f in walk(SRC) if f != "SHA256SUMS.txt"]
lines = [f"{sha(os.path.join(SRC, f))}  {f}" for f in files]
with open(os.path.join(SRC, "SHA256SUMS.txt"), "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(lines) + "\n")

# 2 镜像
os.makedirs(DST, exist_ok=True)
files_all = walk(SRC)
for f in files_all:
    s = os.path.join(SRC, f.replace("/", os.sep))
    d = os.path.join(DST, f.replace("/", os.sep))
    os.makedirs(os.path.dirname(d), exist_ok=True)
    shutil.copy2(s, d)

# 3 逐文件比对
bad = []
for f in files_all:
    a = sha(os.path.join(SRC, f.replace("/", os.sep)))
    b = sha(os.path.join(DST, f.replace("/", os.sep)))
    if a != b:
        bad.append(f)

print(f"files={len(files_all)} mismatch={len(bad)}")
for b in bad:
    print("  MISMATCH", b)
print("OK" if not bad else "FAIL")
