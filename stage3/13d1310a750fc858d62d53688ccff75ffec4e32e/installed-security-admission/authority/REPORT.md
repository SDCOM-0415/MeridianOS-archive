# 部署启动授权与监督：独立宿主验收

- 日期：2026-12-26 15:41–16:04 UTC。主仓提交 SHA 为本批 `stage3/` 下上级目录的 40 位标识。本页的独立测试基线为主仓 `4f962fad0e1fb45389f66591985109b15aaf685e`，叠加授权者后的树 `a7467cd3e853059055d76cffc0d0f17ad154035a`。后续终端和普通会话组合另验，不能把此结果当作组合档实机证据。
- Linux x86-64 隔离容器，无硬件加速、无 QEMU、没有登录凭据、网络或真实磁盘。Rust 1.85.1，目标配套 core；Clang/LLD 19.1.7，GCC 14.2.0（UBSan、首错终止）；mke2fs 1.47.2、sfdisk 2.41.5。测试使用新建临时目录、两个 64 MiB 稀疏 GPT 普通文件，A 的 home 在 ROOT 内，B 用单独 HOME。生成结束后只读，所有用例的写次数均为 0，前后对比两份介质 SHA-256 未变。
- 主仓代码在宿主重新编译，包括只读选择和存储、进程及映射、调度、IPC、内核授权者、init 和两个存储服务的 C 核心。CPU 用户态切换、设备、受保护终端和凭据回调为宿主模拟，第三个子项是**人工登录控制对端**。五个真实静态 ELF 均读入并复核，但不执行其中任何指令；未认证密码、未开启普通会话、未运行 Shell、未证明来宾启动。宿主没有画面，未产生截图；部署启动画面另按本批独立来宾记录判定。

## 复现

从干净主仓根目录执行，`H` 指向本目录下的 `host` 绝对路径，使用仓库要求的目标工具链及已校验的构建工具。在单独目录提供本次目标 core；宿主 rustc 正常使用原配 sysroot。测试代码仅供存档。A/B 由同一模板和同批五程序生成；fixture 仅向 mke2fs 标准输入传输文件树，不生成 tarball。

```bash
set -euo pipefail
D=$(mktemp -d)
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  EXT4_PROBE=1 INSTALLED_AUTHORITY=1 \
  installed-root-programs live-resources installed-root-base
python3 "$H/fixture.py" . "$D/data"
sha256sum "$D/data"/{A,B}/medium.img > "$D/prior"
bash "$H/build.sh" "$D/o"
bash "$H/link.sh" "$D/o"
bash "$H/check.sh" "$D/o" "$D/data"
bash "$H/mixed.sh" "$D/o" "$D/data" "$D/independent"
sha256sum -c "$D/prior"
bash "$H/profiles.sh" "$D/profiles"
```

`profiles.sh` 是同一构建序列的可移植版本，省去测试机专用路径。各脚本的独立输出目录必须隔离；不要在宿主执行目标 ELF。

## 结果

1. **136/136**：34 场景 × 两布局 × 两编译器。每例均有 `reviewed=61/61/61`、`writes=0`、`resources=clean`。正常路径实测每例 92 次模拟回合，3 个子任务、两次绑定读取及两次数据查询、三个角色就绪、首任务向监管者就绪、三项反向停止、三次 WAIT、正常退出，另含 18 次受限操作拒绝。没有通过 mock 授予服务身份或直接返回子 PID。
2. 未注册、无专属终端：拒绝，`status=4 state=1`；已保留隔离终端但无认证来源：`status=4 state=2 tty=1/1`，归还一次，不运行。还覆盖早晚交接不一致、请求和继承不符、顺序不符、主体/端点/栈不足、数据范围不符、有限截止、介质丢失、两方拒绝预留/拒绝绑定/失效、绑定后立即失效、监管及各服务 IPC 撤销、撤销后尝试恢复方向、就绪前后撤销。每例终止后核对调度器、进程表、工作栈、页帧、映射、终端和认证借用及绑定配对、空输出；重新分配全部 IPC 主体与端点至容量上限后归还。
3. **10/10 受信构建错配拒绝**：Clang 在读端不变时只更换进程端一个角色的预期摘要，每个角色各跑 A/B。即使读端五项配对，全部在用户回合及外部保留前拒绝，`status=4 state=0`。
4. **6 次连续构建及 5 个预期拒绝**：同一输出目录，部署受限档 620032 B，显式授权 641536 B，切回受限档 620032 B，连原生流授权 645120 B，默认部署 556032 B，再回授权 641536 B。两次受限、两次显式授权各自散列相同，未选档无授权符号。非法开关、缺进程保护、缺存储、两种内建诊断均拒绝。这些大小是部署模板，不是 Live 大小。

## 前置失败及范围

- 旧子服务 v1 联编曾因未解析 `copy_from_slice::len_mismatch_fail` 失败，切换已经修正的子服务 v2 后重建通过。环境最初缺文件系统工具搜索路径，启用已核验工具后继续。
- 旧模板工具与新模板不一致时，`manifest` 拒绝 `deployment build does not match this tool`。用完全相同开关重建程序工具、资源和模板后，A/B 的 manifest、pack、check-system、seal、verify-system 全部通过。未忽略失败。
- 早期授权版本 112/112 只作中间结果，最终以上述 136+10 为准。部署档缺独立终端、真实凭据或可工作的 logind 运行库时必须拒绝，不把宿主模拟结果当作登录或阶段验收。

[关键行及输入散列](KEYS.txt) · [全量日志 SHA-256 与结论](LOGS.md)
