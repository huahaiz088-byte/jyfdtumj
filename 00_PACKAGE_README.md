# updateEC 全源码包 · 2026-12-11

本包把**更新器（ecupdate）相关的全部可获得源码**放在一处，四类内容分开，避免混为一谈。

```
00_PACKAGE_README.md          本文件
01_ecupdate_server_rust/      生产在跑的这套（Rust + actix-web），含 .git
02_ecupdate_server_nodejs/    同一功能的 Node.js 版服务端（另一仓库），含客户端配置样例
03_easyclick_project_mgmt/    作者的另一个产品：EasyClick 项目管理 + 热更新（MIT）
04_deployment_config/         目标机上这套的部署配置（5 份原文）
MANIFEST.txt                  本包内每个文件的 sha256 + 字节数
```

---

## 1 三个仓库的关系（先看这张表，否则会误判）

| 目录 | 仓库 | 语言 | 与本目标的关系 |
|---|---|---|---|
| `01` | `https://gitee.com/Mr_laogui/EasyClickupdateIecRust` | Rust / actix-web | **就是生产在跑的那套**（行为指纹 7 条全中，二进制 hash 未取） |
| `02` | `https://gitee.com/Mr_laogui/EasyClickupdateIEC` | NodeJS / Express | 同一功能的**前代实现**，协议不同：它是 `/update?project=`，生产是 `/api/check/update?project=&version=` |
| `03` | `https://gitee.com/Mr_laogui/easy-click-project-management` | Rust + Vue | **另一个产品**（Buz 管理 + 资源 + 热更新），不是本目标，收进来仅供比对 |

**判据（为什么说生产跑的是 01 不是 02）**：生产应答里含 `download_timeout` 字段、`download_url` 指向 `/latest`、`needUpdate` 键按字母序——这三点是 Rust 版的 serde 行为；Node 版的路由是 `/update`，且字段形态不同。见 `../R60_DEPLOYMENT_FACTS.md`。

**顺带纠一处上游笔误**：`01/README.md` 第 6 行写「[nodejs版本](https://gitee.com/Mr_laogui/EasyClickupdateIecRust)」，链接指向**它自己**。真正的 Node.js 版是 `02` 这个仓库（`EasyClickupdateIEC`，注意结尾是 `IEC` 不是 `IecRust`，两个仓库名只差几个字符，极易看错）。

---

## 2 `01_ecupdate_server_rust/` 的 git 状态（重要限制）

| 项 | 值 |
|---|---|
| remote | `https://gitee.com/Mr_laogui/EasyClickupdateIecRust.git`（见 `.git/config`） |
| branch | `master` |
| HEAD | `c545968cc8ea4f206ea4dbeeea23ef8ec09e2b7a` |
| 另一个 ref | `refs/tags/2.1.0` → `6429cec579a0f10ad70c0847fea234ea0a556fa8` |
| **克隆深度** | **浅克隆，`.git/shallow` 存在 ⇒ 只有 1 个提交** |
| 文件数 | 107（含 `.git`） |

**因此**：`git log` 只能看到一个提交，`git diff` 无法跨版本比较。要完整历史，需要在有 git 的机器上：

```sh
git clone https://gitee.com/Mr_laogui/EasyClickupdateIecRust.git
```

本机没有 `git.exe`（`Get-Command git.exe` 为空），所以无法制作 `git bundle`，也无法补全历史。这一格记为能力限制，不是遗漏。

---

## 3 `02_ecupdate_server_nodejs/`：完整的 18 个文件

这一份是**逐文件下载并逐个校验过 git blob sha1** 的（不是打包下载，原因见 §6）：

```
sha1(b"blob <len>\0" + content)  ==  API 返回的 sha
18/18 通过，字节合计 614,737
```

其中两个文件值得单独指出：

| 路径 | 是什么 |
|---|---|
| `update/api/server.js`（51,583 B） | Node 版服务端主文件，含 `needUpdate` / `download_url` 逻辑 |
| `update/EC本地更新配置`（约 100 B） | **客户端侧的更新配置样例**，全文只有两句：`update_url` 与 `version`，注释写「update.json 文件修改为上面的」 |

`_FETCH_FILES.tsv` 是本次镜像的逐文件记录（status / bytes / sha1 / path），可直接对撞。

---

## 4 关于「客户端更新器源码」

**没有独立的客户端更新器仓库。** 查了作者公开的 31 个仓库（`https://gitee.com/Mr_laogui/projects`），与本主题相关的只有上表三个；其余是 fork 的第三方项目（salvo / escrcpy / QtScrcpy / crypto-js / DocSys 等）或无关项目（AiSkillBox、fileuploaddownload）。

客户端侧的更新逻辑在 EasyClick 运行环境内部，公开面只留下**配置**这一层：

```json
{
  "update_url": "http://xxx.xxx.xxx:3008/update?project=项目名",
  "version": "1.0.0"
}
```

也就是说：**能拿到的是"客户端怎么被配置"，拿不到"客户端怎么发请求"。** 客户端取版本、比对、下载 `.iec`、热替换的具体实现，不在这三个仓库里。

`03` 里的 `easyclick_sdk/apiSDK.js` 是**项目管理 API 的 SDK**（建 Bug、拉资源下载链接），**不是更新器**——两者容易混，特此标明。

---

## 5 `04_deployment_config/`：5 份原文

| 文件 | 说明 |
|---|---|
| `config.toml.deployed-5098` | 操作方部署包里的那份，`port = 5098`（上游默认是 3008） |
| `updateEC.service.vendor` | 发行版自带 unit：`Type=forking` + `User=root` + 跑 `updateEC-service.sh` |
| `updateEC-service.sh.vendor-ecupdate` | 部署包 `data/ecupdate/` 版（CRLF 行尾） |
| `updateEC-service.sh.vendor-ecupdate-linux` | 部署包 `data/ecupdate-linux/` 版（CRLF，与上差 1 B） |
| `updateEC-service.sh.upstream-master` | 上游版（LF） |

三份脚本 `Compare-Object` 后**文本完全相同，只差行尾**；不要按字节差去推「被改过」。
**现网 unit 与这份发行版不是同一份**：现网是 `User=ecupdate` + `NoNewPrivileges` + 直接跑二进制、不走脚本。

---

## 6 本包**没有**的东西（逐条写清，避免当成"没有风险"）

| 缺什么 | 为什么 |
|---|---|
| 生产 `updateEC` 二进制 | 需机内立足点；其 hash 至今 `U` |
| 现网 unit 全文 | 11-30 只采到 7 个字段名 + 2 个值 |
| nginx vhost 原文 | 从未读到 `/www/server/panel/vhost/nginx/*.conf` |
| `02` / `03` 的 `.git` | Gitee 的归档下载在本机出口不可用（见下），只能逐文件取，拿不到 git 对象 |
| 客户端更新器实现 | 见 §4，公开面不存在 |

**为什么 `02`/`03` 没有 `.git`**：`https://gitee.com/{owner}/{repo}/repository/archive/master.zip` 在本机出口实测被网关拒绝（`400 [session-xxx] reject by [gitee]`，45 B 纯文本）；加 Referer 后返回 200 但 `content-type: text/html`、45,828 B，不是 zip。所以改走「取全树 + 逐文件 raw」，代价是拿不到 git 对象。

**为什么 `02`/`03` 仍然可信**：每个文件都用 git blob sha1 复算过，失败会重试并在 `_FETCH_FILES.tsv` 标 `FAIL_GET` / `SHA1_MISMATCH`。本轮结果 `18/18` 与 `79/79` 全部 `OK`，字节合计与仓库树统计**逐字节相等**（614,737 / 1,091,818）。

---

## 7 怎么核验这个包

```sh
# 1) 全包逐文件哈希（与 MANIFEST.txt 对撞）
cd updateEC_full_sources_20261211
sha256sum -c MANIFEST.txt          # 或 grep -v '^#' MANIFEST.txt | sha256sum -c

# 2) 02 / 03 的逐文件 git sha1（已含在各自 _FETCH_FILES.tsv）
cd 02_ecupdate_server_nodejs
awk -F'\t' 'NR>1 && $1=="OK"{print $3"  "$4}' _FETCH_FILES.tsv | head
```

MANIFEST.txt 里的路径是相对本包根目录的，含 `01_.../.git/...` 全部对象。

---

## 8 一句话

**能公开拿到的，这里全了：Rust 版（生产在跑，浅克隆含 `.git`）+ Node 版（另一仓库，18 文件全验）+ 另一个产品（79 文件全验）+ 部署配置 5 份。拿不到的，逐条写在 §6，没有用推测填空。**
