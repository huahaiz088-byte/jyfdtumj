#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""R62 报告数字自校验。
从「仓库源码」与「原始探针响应」两侧重取文档里引用的每一个数字/片段。
任何一条失败 => 文档与证据脱节，必须改文档，不许改校验器。
用法： python R62_VERIFY.py <repo_root> [probe_response.json]
"""
import sys, os, json, re, hashlib

ROOT = sys.argv[1] if len(sys.argv) > 1 else r"C:\Users\austin\WorkBuddy\2026-12-07-momo\src_audit\jyfdtumj"
PROBE = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                                          "raw", "r62_path_semantics_probe.response.json")

ok = fail = 0
def chk(name, cond, detail=""):
    global ok, fail
    if cond:
        ok += 1
        print(f"[PASS] {name}")
    else:
        fail += 1
        print(f"[FAIL] {name}  {detail}")

def rd(p):
    with open(os.path.join(ROOT, p), "r", encoding="utf-8", errors="replace") as f:
        return f.read()

def lines(p):
    return rd(p).splitlines()

# ---------- 0 仓库体量 ----------
allf = []
for dp, dn, fn in os.walk(ROOT):
    for f in fn:
        allf.append(os.path.join(dp, f))
chk("仓库文件数 = 191", len(allf) == 191, f"实际 {len(allf)}")
total = sum(os.path.getsize(p) for p in allf)
chk("仓库字节数 = 42611375", total == 42611375, f"实际 {total}")

def count(sub):
    n = 0
    for dp, dn, fn in os.walk(os.path.join(ROOT, sub)):
        n += len(fn)
    return n
chk("01 文件数 = 74", count("01_ecupdate_server_rust") == 74, f"实际 {count('01_ecupdate_server_rust')}")
chk("03 文件数 = 75", count("03_easyclick_project_mgmt") == 75, f"实际 {count('03_easyclick_project_mgmt')}")
chk("02 文件数 = 18", count("02_ecupdate_server_nodejs") == 18, f"实际 {count('02_ecupdate_server_nodejs')}")

# ---------- 1 01 路由与中间件 ----------
m = rd("01_ecupdate_server_rust/src/main.rs")
chk("main.rs .service( = 21", m.count(".service(") == 21, f"实际 {m.count('.service(')}")
chk("main.rs .route( = 11", m.count(".route(") == 11, f"实际 {m.count('.route(')}")
chk("main.rs 唯一 wrap = RequestLogger", re.findall(r"\.wrap\(([^)]*)\)", m) == ["middleware::RequestLogger"],
    str(re.findall(r"\.wrap\(([^)]*)\)", m)))
chk("main.rs 无 auth/鉴权字样", not re.search(r"(?i)\b(auth|jwt|token|basic)\b", m))
chk("main.rs 绑定 0.0.0.0", 'format!("0.0.0.0:{}"' in m)
ml = lines("01_ecupdate_server_rust/src/main.rs")
chk("/server.log 在 :74-78 且 GET+DELETE 同挂",
    "/server.log" in ml[74] and "web::get()" in ml[75] and "web::delete()" in ml[76],
    f"{ml[73]}|{ml[74]}|{ml[75]}|{ml[76]}")

# ---------- 2 上传链 ----------
sl = lines("01_ecupdate_server_rust/src/server.rs")
chk("server.rs:770 只拦 InvalidInput", "InvalidInput" in sl[769], sl[769].strip())
chk("server.rs:781 调 process_upload", "process_upload" in sl[780], sl[780].strip())
pl = lines("01_ecupdate_server_rust/src/storage/upload/processor.rs")
chk("processor.rs:86 强制 .iec 后缀", 'format!("{}.iec", version)' in pl[85], pl[85].strip())
chk("processor.rs:90 先 save_file", "FileStorage::save_file" in pl[89], pl[89].strip())
chk("processor.rs:92 再 rename", "fs::rename" in pl[91], pl[91].strip())
chk("processor.rs:125 后判 confirm_replace", "confirm_replace" in pl[124], pl[124].strip())
chk("落盘(90) 早于 确认(125)", 89 < 124)
vl = lines("01_ecupdate_server_rust/src/storage/upload/validator.rs")
chk("validator.rs:45 只数点数", "split('.').count() == 3" in vl[44], vl[44].strip())

# ---------- 3 路径校验 ----------
vrs = lines("01_ecupdate_server_rust/src/storage/meta/version.rs")
chk("version.rs:101-105 只允许 alnum + '.'",
    "fn validate_version_format" in vrs[100] and "is_ascii_alphanumeric() || c == '.'" in vrs[103],
    f"{vrs[100].strip()}|{vrs[103].strip()}")
chk("version.rs:20 正则定义但未使用",
    "PROJECT_NAME_REGEX" in vrs[19] and rd("01_ecupdate_server_rust/src/storage/meta/version.rs").count("PROJECT_NAME_REGEX") == 1)
chk("version.rs:47 file_hash 字段（无 rename）",
    "file_hash" in vrs[46] and "rename" not in vrs[46], vrs[46].strip())

prj = rd("01_ecupdate_server_rust/src/storage/meta/project.rs")
chk("project.rs with_extension(\"json\") × 3", prj.count('.with_extension("json")') == 3,
    str(prj.count('.with_extension("json")')))

# ---------- 4 删除 / 清理 / panic ----------
mg = lines("01_ecupdate_server_rust/src/storage/version/manager.rs")
chk("manager.rs:409 delete 用 base_dir.join(file_path)", "self.base_dir.join(&v.file_path)" in mg[408], mg[408].strip())
chk("manager.rs:497 swap(keep - 1, pos)", "versions.swap(keep - 1, pos)" in mg[496], mg[496].strip())
chk("server.rs:1203 keep 解析默认 3", 'query.get("keep")' in sl[1202], sl[1202].strip())
cargo = rd("01_ecupdate_server_rust/Cargo.toml")
chk("Cargo.toml panic = 'abort'", "panic = 'abort'" in cargo)

# ---------- 5 下载 md5 死代码 ----------
dv = lines("01_ecupdate_server_rust/src/storage/download/validator.rs")
chk("download/validator.rs:87 读 [\"md5\"]", 'target_version["md5"]' in dv[86], dv[86].strip())
dp = rd("01_ecupdate_server_rust/src/storage/download/processor.rs")
chk("processor.rs 有 expected_md5 的 Some 分支", "if let Some(expected_md5)" in dp)
chk("序列化键 file_hash ≠ 读取键 md5 ⇒ 恒 None", "file_hash" in vrs[46] and "md5" not in vrs[46])

# ---------- 6 日志 ----------
lg = lines("01_ecupdate_server_rust/src/utils/logger.rs")
chk("logger.rs:271 temp = with_extension(\"tmp\")", 'with_extension("tmp")' in lg[270], lg[270].strip())
chk("logger.rs:285 Command::new(\"tail\")", 'Command::new("tail")' in lg[284], lg[284].strip())
chk("logger.rs:108 .write_test 写 b\"test\"", 'b"test"' in lg[107], lg[107].strip())

# ---------- 7 全仓搜索的零值 ----------
def grep_all(pat, exts=(".rs", ".js", ".sh", ".toml")):
    hits = []
    for dp, dn, fn in os.walk(ROOT):
        for f in fn:
            if not f.endswith(exts):
                continue
            p = os.path.join(dp, f)
            try:
                t = open(p, "r", encoding="utf-8", errors="replace").read()
            except Exception:
                continue
            for i, ln in enumerate(t.splitlines(), 1):
                if re.search(pat, ln, re.I):
                    hits.append(f"{os.path.relpath(p, ROOT)}:{i}:{ln.strip()[:90]}")
    return hits

chk("全仓 auth-push/push_gateway/auth_new = 0", len(grep_all(r"auth-push|push_gateway|auth_new")) == 0,
    str(grep_all(r"auth-push|push_gateway|auth_new")[:3]))
chk("全仓 unzip/extract/zip:: = 0", len(grep_all(r"\bunzip\b|\bextract\b|zip::")) == 0,
    str(grep_all(r"\bunzip\b|\bextract\b|zip::")[:3]))
chk("02 child_process = 0", len(grep_all(r"child_process")) == 0, str(grep_all(r"child_process")[:3]))
cmd = grep_all(r"Command::new")
chk("全仓 Command::new 仅 tail 一处（另一处是 std::process::id 的误配）",
    len(cmd) == 1 and 'Command::new("tail")' in cmd[0], str(cmd))
chk("Rust 侧 systemctl/crontab/sudo = 0",
    len([h for h in grep_all(r"systemctl|crontab|cron\.d|\bsudo\b") if h.startswith("01_")]) == 0)

# ---------- 8 03 任意写 ----------
r3 = rd("03_easyclick_project_mgmt/backend/src/handlers/resources.rs")
chk("03 resources: file.name() 原样取", "file.name().unwrap().to_string()" in r3)
chk("03 resources: 无净化", not re.search(r"basename|sanitize|replace\(", r3))
s3 = rd("03_easyclick_project_mgmt/backend/src/services/resource.rs")
chk("03 resource.rs: fs::write(file_path, &file_data)", "fs::write(&file_path, &file_data)" in s3)
p3 = rd("03_easyclick_project_mgmt/backend/src/utils/paths.rs")
chk("03 paths.rs: resources(project_id).join(file_name)", 'Self::resources(project_id).join(file_name)' in p3)
m3 = rd("03_easyclick_project_mgmt/backend/src/main.rs")
chk('03 main.rs: allow_origin("*")', '.allow_origin("*")' in m3)
hoops = re.findall(r"\.hoop\(\s*([A-Za-z_]+)", m3)
chk("03 main.rs: hoop 仅 cors/Compression/Logger",
    hoops == ["cors", "Compression", "Logger"], str(hoops))
h3 = rd("03_easyclick_project_mgmt/backend/src/services/hot_update.rs")
chk("03 hot_update.rs: confirmed 只是布尔字段", "if !confirmed {" in h3)
chk("03 hot_update.rs: fs::write 早于 conn.commit", h3.index("fs::write(&file_path") < h3.index("conn.commit()"))
chk("03 下载丢弃 project_id", "_project_id" in rd("03_easyclick_project_mgmt/backend/src/handlers/hot_updates.rs"))

# ---------- 9 02 项目名正则 ----------
s2 = rd("02_ecupdate_server_nodejs/update/api/server.js")
chk("02 validateProjectName 正则存在", r"^[a-zA-Z0-9][a-zA-Z0-9_-]{1,49}$" in s2)

# ---------- 10 探针响应（Rust 路径语义实测） ----------
if os.path.exists(PROBE):
    raw = json.load(open(PROBE, "r", encoding="utf-8"))
    out = raw.get("stdout", "")
    chk("探针 success=true", raw.get("success") is True)
    chk('实测 semver("/data/apps/auth_new/x") = false', 'ver="/data/apps/auth_new/x" semver=false' in out)
    chk('实测 semver("/etc/logrotate.d/x.1.2") = false', 'ver="/etc/logrotate.d/x.1.2" semver=false' in out)
    chk('实测 join(绝对) = /tmp/evil', 'join_abs="/tmp/evil"' in out)
    chk('实测 with_extension("..") 原样返回',
        'proj=".." joined="/srv/ec/api/projects/.." with_ext="/srv/ec/api/projects/.."' in out)
    chk('实测 alpha.beta → alpha.json', 'proj="alpha.beta" joined="/srv/ec/api/projects/alpha.beta" with_ext="/srv/ec/api/projects/alpha.json"' in out)
    chk('实测 project="." → projects.json', 'with_ext="/srv/ec/api/projects.json"' in out)
else:
    chk("探针响应存在", False, PROBE)

# ---------- 11 R62-E 反证复核（框架层证据） ----------
SALVO = os.path.join(os.path.dirname(os.path.abspath(ROOT)), "crate_probe", "salvo", "salvo_core-0.88.1")

def srd(p):
    with open(os.path.join(SALVO, p), "r", encoding="utf-8", errors="replace") as f:
        return f.read()

def s_lines(p):
    return srd(p).splitlines()

if os.path.isdir(SALVO):
    form = srd("src/http/form.rs")
    chk("[E] salvo form.rs 存在 Sanitize filename 净化块",
        "Sanitize filename by removing invalid characters" in form)
    chk("[E] salvo 净化字符集含 '/' 与 '\\\\' 与 NUL",
        "'/' | '\\\\' | '\\0'" in form,
        "未匹配到过滤器字符集")
    chk("[E] FilePart.name 来自净化后的 name（不是 field.file_name() 原值）",
        "Ok(Self {\n            name," in form.replace("\r\n", "\n"))
    fl = s_lines("src/http/form.rs")
    chk("[E] form.rs:73 只有带 Content-Type 的 part 才算文件",
        "CONTENT_TYPE).is_some()" in fl[72], fl[72].strip())

    ps = srd("src/routing/path_state.rs")
    chk("[E] PathState 先 split('/') 再 decode",
        ps.index(".split('/')") < ps.index("decode_url_path_safely(p)"))

    rt = srd("src/routing.rs")
    chk("[E] decode_url_path_safely = 无条件 percent_decode（无 %2F 例外）",
        "percent_decode_str(path)" in rt and "2F" not in rt.split("fn decode_url_path_safely")[1][:200])

    fpath = srd("src/routing/filters/path.rs")
    chk("[E] NamedWisp 把整段 picked 塞进 param",
        "state.params.insert(&self.0, picked);" in fpath)
    chk("[E] PathState::new 取自 req.uri().path()（原始未解码）",
        "PathState::new(req.uri().path())" in srd("src/service.rs"))

    # 03 侧：强制 resources 子目录 + root() 裸用
    p3l = lines("03_easyclick_project_mgmt/backend/src/utils/paths.rs")
    chk("[E] 03 paths.rs: resources() 拼字面量 \"resources\"",
        'Self::root(project_id).join("resources")' in p3l[41], p3l[41].strip())
    chk("[E] 03 paths.rs: resource_file = resources().join(file_name)",
        "Self::resources(project_id).join(file_name)" in p3l[53], p3l[53].strip())

    pj3 = rd("03_easyclick_project_mgmt/backend/src/services/project.rs")
    chk("[E] 03 project.rs: remove_dir_all(ProjectPaths::root(id))",
        "fs::remove_dir_all(&project_dir)" in pj3 and "ProjectPaths::root(id)" in pj3)
    a3 = rd("03_easyclick_project_mgmt/backend/src/api/projects.rs")
    chk('[E] 03 路由：projects/{id} 挂 DELETE', 'Router::with_path("{id}")' in a3 and ".delete(" in a3)

    c3 = rd("03_easyclick_project_mgmt/backend/src/config.rs")
    chk('[E] 03 默认绑 127.0.0.1（远端不可直连）', '"127.0.0.1".to_string()' in c3)
    chk('[E] 03 Cargo.toml salvo = "0.88.1"',
        'salvo = { version = "0.88.1"' in rd("03_easyclick_project_mgmt/backend/Cargo.toml"))

    # 01 侧：两套拼法并存（format! vs with_extension）
    chk("[E] 01 同时存在 format!(\"{}.json\") 与 with_extension(\"json\") 两种拼法",
        'format!("{}.json", project)' in sl[976] and prj.count('.with_extension("json")') == 3,
        sl[976].strip())
else:
    chk("[E] salvo crate 源码存在", False, SALVO)

print(f"\n==== {ok} PASS / {fail} FAIL ====")
sys.exit(1 if fail else 0)
