# EasyClick 客户端更新器：源码/安装包**没有**；能给的是包样本、容器结构、协议契约与工具

> 先给结论，避免你按错误预期翻包：**负责"请求 `/api/check/update`、下载 `.iec`、校验 MD5、安装更新"的那段代码，我们一份都没有。** 它属于 EasyClick 引擎，闭源。本机也没有它的安装包。
> 下面把这句结论的证据、以及"替代能拿到什么"逐条列清。

---

## 1 为什么说没有

| 查证方向 | 结果 |
|---|---|
| 本机全盘按名检索 `*easyclick*` / `*.apk` | 只命中 `plugin_moyufuzhu.apk`（**20 B，占位文件**，不是安装包）与 `crack\momo_launch.exe`（213 KB，是**陌鱼 launcher**，不是 EasyClick） |
| 作者公开仓库（31 个） | 只有服务端两版（Rust / Node）+ 项目管理；**无客户端引擎** |
| 客户端侧公开面 | 只有配置文件 `update.json`（`update_url` + `version`），见 `04_config/EC本地更新配置`（136 B） |
| 我们手上的 `update.json` 形态 | 就是"EC 本地更新配置"，说明**拉取/比对/安装是引擎内置行为**，由 `update.json` 驱动，不是脚本 |

⇒ 那四个动作（请求、下载、校验、安装）在**引擎二进制**里，不在任何我们能读到的文本中。

---

## 2 我们**有**什么（本包内容）

```
01_iec_samples/   6 个 .iec（作者发过的真实包，加密未解）
02_structure/     IEC 容器内条目清单（名字清单，非明文）
03_tools/         我们写的 5 个 IEC 处理脚本（解包/造包/试钥/破容器）
04_config/        EC 本地更新配置（update.json 样例）
```

### 2.1 六个包（`01_iec_samples/`）

| 文件 | 字节 | sha256 前 16 |
|---|---|---|
| `kouxin.iec` | 763,512 | `EC20490B8DF678A6` |
| `lianxin.iec` | 238,371 | `D56A5BBA1E80DCB4` |
| `momo.iec` | 2,722,444 | `473BE2C61B4BB783` |
| `momoding.iec` | 1,979,989 | `7A3AB5CB23F19D69` |
| `momonew.iec` | **3,360,644** | `B609345B503FE450` |
| `momozhuce.iec` | 538,406 | `6CDCCC433B333C40` |

⚠️ **`momonew.iec` 不是现网那个**。现网 `2.5.70` 是 **3,363,524 B**（今天 18:10 实测），本地这份 3,360,644 B，**差 2,880 B**，对应 `2.5.45`。**现网 2.5.70 的包我们没有。**

### 2.2 容器结构（`02_structure/IEC_ENTRY_LIST.txt`）

能列出条目，说明它是 zip 形态的容器，内含 EasyClick 工程的编译产物：

```
update.json              ← 更新配置
__release__.info         ← 发布信息
jar/main.clz  jar/main.jar   ← 主工程编译产物
uijar/main.clz  uijar/ui.jar ← UI 工程
layout/*.html  layout/css/*  ← 界面
slib/*                   ← 脚本库
plugin/moyufuzhu.apk     ← 插件（占位 20 B）
res/*.png  res/pinyin-data.json
META-INF/MANIFEST.MF
```

**但拿不到明文**：除 `layout/res/1781099027325.png`（7.7 MB，意外为明文）外，其余条目在我们解出的树里都是 11–25 B 的**名字占位**。2.5.70 全文件 **熵 7.9999 / 256 种字节 / magic `IEC2` / 无明文文件表** ⇒ 整体加密（不是签个名，是加过密）。

### 2.3 五个脚本（`03_tools/`）

| 脚本 | 干什么 | 结果 |
|---|---|---|
| `_iec2unzip.py` | 按 zip 结构试解 IEC2 | 只得到条目名 |
| `_iec_unpack.py` | 另一种解包路径 | 同上 |
| `_iec2_crack.py` | 试破 IEC2 容器 | 未成功 |
| `_iec_key_test.py` | 试候选密钥 | 未命中 |
| `_iec_forge.py` | 造一个引擎认的包 | **失败**——造出来的包引擎不认 |

**这五个脚本的价值不是"能用"，而是"记录了我们试过哪些路、为什么不通"**，省得重复走。

---

## 3 从**服务端**反推出来的客户端契约（这段是可用的）

虽然没源码，但服务端的行为把客户端**必须做什么**钉死了。今天 18:10 的实测应答：

```
GET /api/check/update?project=momonew&version=0.0.0
→ 200 {"dialog":true,"download_timeout":300,
       "download_url":"https://ecupdate.xiuta.cn/api/download/momonew/latest",
       "force":false,"md5":"ab8609c85104a474431d28351ffd8b72",
       "msg":"🟢 版本更新\n当前版本: 0.0.0\n最新版本: 2.5.70\n\n更新内容:\n修复部分问题 [2026-11-30 20:38:30]",
       "needUpdate":true,"version":"2.5.70"}
```

| 字段 | 客户端必须拿它做什么 |
|---|---|
| `needUpdate` | 唯一开关：false 就什么都不做 |
| `version` | 与本地 `update.json` 的 `version` 比对；成功后要写回 |
| `download_url` | 下载地址。服务端给的是 `/latest`（不是文件名），且**直接 200 流**（今天实测 `content-length: 3363524`，`accept-ranges: bytes`） |
| `md5` | 下载完**本地算 MD5 比对**——这是唯一完整性校验，服务端不做签名 |
| `download_timeout` | 300 秒（客户端侧超时，不是服务端） |
| `force` | 强制更新：跳过"用户点取消" |
| `dialog` | 是否弹确认框 |
| `msg` | 弹窗正文，含版本与更新说明 |

**流程必然是**：读 `update.json` → GET check/update → 比 `needUpdate` → 下载 `download_url` → 算 MD5 与 `md5` 比 → 把新 `.iec` 交给引擎 → 更新 `update.json` 的 `version`。

**但"怎么实现"仍全是 `U`**：用什么 HTTP 库、是否支持断点续传、MD5 不匹配时重试几次、`.iec` 是覆盖原文件还是解到新目录、失败怎么回滚——这些只有引擎源码能给。

---

## 4 要真拿到那段实现，只有三条路

| 路 | 前置条件 | 能拿到什么 | 拿不到什么 |
|---|---|---|---|
| **A. 抓包（MITM）** | 一台跑客户端的设备 + 能装 CA 证书 | 真实请求头（UA、是否带 token）、下载时序、失败重试行为 | 代码 |
| **B. 反编译** | **拿到 EasyClick 引擎的 APK/EXE**（本机没有） | `update.json` 解析、HTTP 调用、MD5 校验、安装逻辑的反编译结果 | 源码原样 |
| **C. 找安装包** | 从用户侧导出（手机 `adb pull` 或 PC 安装目录） | 同 B，且能拿到引擎版本对应的实现 | 同上 |

**A 最便宜**：一条 `GET /api/check/update` 的请求头就能告诉我们客户端用什么 UA、带不带凭据、`version` 传的是自己写的还是引擎版本号——这直接决定服务端日志能不能按客户端分群。

**B/C 的卡点是样本**：本机 0 个可用样本，`plugin_moyufuzhu.apk` 只有 20 B。

---

## 5 一句话

**你要的那段代码在 EasyClick 引擎里，闭源、本机无安装包、作者也没开源。** 能给的是：6 个真实 `.iec` 样本、容器条目清单、5 个失败但记录了路线的解包脚本、以及从服务端反推出来的**完整协议契约**——契约足够复刻一个"能被这个服务端喂饱"的客户端，但复刻不出"引擎怎么装包"。

---

## 6 没做的事

未对目标发任何请求（本包全部离线组装）；未在任何设备上安装/运行 EasyClick；未尝试用 `_iec_forge.py` 造包上传；未提供任何密钥或口令。
