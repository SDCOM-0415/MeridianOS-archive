# 已安装系统：核验后的一次性会话交接（仅宿主）

- 日期：2026-12-31。主仓提交：`5de765bd5c2736d75bcb3faf3c6a903a58debf91`。测试树 `83221eb4abe85cf7182c8ca1846b9937556e1d4e`；基线 `c8d0a00f4c99f14217c02601b1771e7de2758143`。
- 环境：Linux x86-64 独立容器，无虚拟化加速。rustc 1.85.1，Clang/LLD 19.1.7，GCC 14.2.0，测试 Python 3.13.5。运行真实调度器逻辑，以 ucontext 代替架构切换和 IRQ。
- 范围：真实登记、终端、驻留凭据、输入保管、专用核验任务、三次记录借用、随机量交接、60 万轮 PBKDF2、会话领取/提交/撤销回调、调度器角色 1 预约与发布、实际 LINE_ECHO PTY。宿主替代设备、熵源、介质和记录、服务身份、监督收件事实、独立授权策略及上层进程发布调用者。只截取**真实登记成功**的回调表进行测试，未替换回调判定。合成口令、账户记录及其校验摘要仅经匿名管道和内存传递；公开程序摘要与合成卷说明只作临时测试输入。
- **未验证**：真实部署审批、固定 logind 传递认证请求、真实账本密封用户映射和发布确认、来宾角色 1 执行、登录或根卷双固件启动。回调提交和调度器发布测试不等于进程账本已交付用户会话。未运行 QEMU、未制作 ISO、不含来宾截图或真实凭据。此证据不改变路线图验收。

## 命令与结论

在主仓根目录执行；`T` 指本目录下宿主用例所在位置。基线与候选各在独立构建树使用相同参数，`W=0` 和 `W=1` 各构建一次。编译使用部署目标 `x86_64-unknown-uefi` 的 Rust 核心库及仓库工具链。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=1 \
  INSTALLED_LOGIN_WORKER="$W" installed-login-owner installed-root-base
CC=gcc OPT=2 bash "$T/host.sh"
CC=clang OPT=1 bash "$T/host.sh"
CC=gcc OPT=2 PROBE=1 bash "$T/host.sh"
CC=clang OPT=1 PROBE=1 bash "$T/host.sh"
python3 "$T/compare.py" "$BASE_OFF" "$CANDIDATE_OFF"
python3 "$T/compare.py" "$CANDIDATE_ON" "$INDEPENDENT_ON"
```

两档构建通过。无探针矩阵：GCC、Clang 各 189×2=378 例通过；另行运行的复制后擦除探针各 12×2=24 例通过。独立工作树再次运行的 GCC 378 例亦通过，不重复计数。五份用户 ELF 逐字节不变。代码差异检查、变更链接和 Markdown 围栏检查通过。宿主每例一个独立进程，布局 A 为 ROOT 内 HOME，B 为独立 HOME。每档前 110 例重跑原核验路径，新增 79 例。用例 200–221 及 272 覆盖仅 Checked、未领取、拒绝、非控制台、许可缺失/替换、原申请及修订、期限、回调期间失权和领取撤销；222–255 覆盖错误壳任务/地址空间/角色/首进程、旧 PTY、篡改声明、切换中失权、部分提交回滚、新旧申请隔离及幂等清理；256–271 覆盖租约、核准对象、受保护流、卷与挂载变化；273–276 覆盖发布时刻与最后暂存检查之间的截止、回拨和迟到观察；277–278 覆盖完整及部分附加组、umask 与子项委派。探针只改一次性源码副本，检查复制后失权和放开保护前擦除，不替代无探针测试。

## 原始构建差异与失败保留

关闭专用核验档时，直接比较构建 SHA 清单失败（`diff -u` 返回 1）；最初的比对器误要求两份 COFF 等长，也失败（`assert len(left)==len(right)`）。不是主程序构建失败。改用只读解析器核对 PE 调试目录、COFF 非调试节的属性/长度/数据、重定位、行记录、符号和字符串，不改动产物。结果：

- 关闭档两份 PE 各 707072 B，只有 CodeView RSDS GUID 8 字节不同。调度器 OBJ 77032→77036 B，`.debug$S` 长 4 B；除 `.debug$S/.debug$T`，47/49 节的上述字段一致。原始 PE SHA-256 分别为 `ad4270da1a69ce8a849436f7db3381df758270956144c30c550133a560f76c84`、`af02f7a1ed0b630c4162d32f3255e4ead1aad680f3925b316a4280df320a76ae`。
- 开启档候选与独立复建 PE 各 829440 B，仅 RSDS GUID 7 字节不同；调度器 OBJ 仅 COFF 时间戳不同。原始 PE SHA-256 分别为 `8dac0bd842aca0c8fe089c42a80020a4f9186759e9206cca4c7b622a66ffd732`、`e930ba7165420088c6a60674d56d6c639aee98743e30644cd2b9d93a639ae531`。
- 这不是位级可重现性通过。**实际批准必须逐份绑定完整原始字节**，不得用调试差异分析代替核准或跨构建复用。

## 最终树宿主关键日志

```text
Host rustc 1.85.1 (4eb161250 2025-03-15) gcc (Debian 14.2.0-19) 14.2.0 opt=2
layout=1 worker/session 189 independent process scenarios passed
layout=2 worker/session 189 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) Debian clang version 19.1.7 (3+b1) opt=1
layout=1 worker/session 189 independent process scenarios passed
layout=2 worker/session 189 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) gcc (Debian 14.2.0-19) 14.2.0 opt=2
Probe only: post-copy expiry/revocation and destination erasure before guard release
layout=1 worker/session 12 independent process scenarios passed
layout=2 worker/session 12 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) Debian clang version 19.1.7 (3+b1) opt=1
Probe only: post-copy expiry/revocation and destination erasure before guard release
layout=1 worker/session 12 independent process scenarios passed
layout=2 worker/session 12 independent process scenarios passed
```

## 完整日志指纹（仅保留结论、关键段与 SHA-256）

- `base-on.log`：独立工作树基线开启档通过；`aef57b8a9a4bc68b73c11a48ad75a7b9ee4ff7a6e0bf83d5644d54f95cdfcd4c`。
- `root-draft3.log`：独立工作树最终树开启档通过；`ce515632c619bab0310fff6f8f90b7b262e9c8bb8a5ae066908e2e2c21cbc9ff`。
- `root-host-gcc.log`：独立工作树 GCC + Rust opt2 另行重跑，189×2 通过；`314192190d7ff72257d1bbc2c6af4562d31e40b9473dc4ba06eaef0862196ff5`。
- `root-host-clang.log`：独立工作树 Clang + Rust opt1 擦除探针，12×2 通过；`29a030b161dbbb23370899144995e85e9380e21a053fe4e9d04064824732a6a0`。
- `base.log`：基线开启档通过；`c8a26a5d632e16e39ca2e4e946c9007b33d91a4a763624d2cf4020a7c2557b28`。
- `draft1.log`：初稿开启档通过；`108fbe70e8d4c190af0842c17a8fd11fe76056ea36b9f8860b1f039824e40f02`。
- `draft3.log`：最终树开启档通过；`221b36fa8259ec08ada8ad0df24af9c81d793546e17c8386c7aae06ae162e632`。
- `off-base.log`：基线关闭档通过；`732b0698fc7c79f45acc2c6f803dc5d0ebc4321e28382d82efb7688bc5de0be7`。
- `off-target.log`：最终树关闭档通过；`0d613d33166375de904065d75ff6d35c0bce5eb728e9e9567e0ee1a257497eae`。
- `off.diff`：直接比较原始 SHA 失败：COFF/PE 非逐字节一致；`8f702b98d4941af3f4db7b9c8b003e8623691283658571e1a1a4830e7924765e`。
- `closed-cross-check.log`：初版解析器失败：COFF 调试节长度变化；`f18db4c3e73a308242ba95e836b9036a6c37de35bc3935e215d73597eddfce85`。
- `closed-cross-check2.log`：关闭档只读复核通过：PE GUID 8 字节差异；COFF 47 非调试节相同；`77fe237cd63219b8296bb160442271d19fc9cf89981bcb13e752294f7c9574a3`。
- `draft3-cross-check.log`：开启档首次独立比对通过，非全字节相同；`a9dd5852a9d7ceeda75854aecbde54de7a032ff3f781888677453e32ad661037`。
- `draft3-cross-check2.log`：开启档二次独立比对通过：PE GUID 7 字节差异；COFF 48 非调试节相同；`b824f186bb33a3e3360aaa13d1d4d7f0f5073d4cba9a2889e3fd4d2664977be0`。
- `prior-baseline.log`：早期草稿用旧保管方回归 6×2 通过；`955e839b7c4659d2ecee17fe93bf3a9b59e68516ee6446c56cc8bab32b470605`。
- `draft-host1.log`：宿主早期回归 13×2 通过；`de71772d52882b1cb44af790d6b9856680049588995ba62a44cc61d30c7d5447`。
- `draft-host2.log`：中间版本（加入最后暂存时刻检查前）186×2 通过；`e91264fdbd73d500465afd86e419616502f4a9a0586b9146915baea852648a14`。
- `draft3-smoke.log`：最终树 Clang 抽查 12×2 通过；`a8a34e7b546b93ace322c9acf9edd383670b17113488034529c39bfc282f5bde`。
- `docs.log`：变更链接、围栏、树和 git diff --check 通过；`3130c171b4c045f190ac66cf6216f6214b066829a2239fc931db5a314ce65b2a`。
- `final-gcc-2-0.log`：GCC + Rust opt2，189×2 通过；`314192190d7ff72257d1bbc2c6af4562d31e40b9473dc4ba06eaef0862196ff5`。
- `final-clang-1-0.log`：Clang + Rust opt1，189×2 通过；`bec0a89a9a43239ce6c9508531ee04bb34bcaa90e74aeee690254cedc76d93d7`。
- `final-gcc-2-1.log`：GCC + Rust opt2 擦除探针，12×2 通过；`5f24731f795ec53e80960f41b4973d37f2dbf6154fbe6cafd217ad075b839ed4`。
