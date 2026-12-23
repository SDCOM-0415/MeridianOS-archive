# 3A-4 / S3-INIT：易失账户与组目录

受测源码 `f832efda9330dbb9d6f7e2544a705ef34c9d4f1c`、树 `bbb9c159d48bb62a335ad78f6d1eb3aae07c6adb`、父 `c5488ad2aa1ef8a433228a1b1e231340cac6167a`。2026-12-23（UTC+08），独立源码及据此建立的外置夹具；正式归档按主仓最终 SHA。

**范围**：仅可信串行内核服务线程可提交与查询。8 账户、8 组、内联版本/大小/预期代次校验，全部行有效才替换；账户与组各自名称/数字唯一，账户首选组必须存在，支持按名称与 UID/GID 查询副本。名称 1–23 ASCII，精确匹配，初始小写字母；尾部填零；ID 不能为 0 或 UINT32_MAX。不存在默认账户，模块重启清表并推进代次。数据不属于系统身份、成员资格或权限声明；不保存凭据、密码，不做认证、登录、提权、执行、持久文件格式或公开用户 ABI；不改原启动或 Shell。S3-INIT 账户与登录里程碑未关闭。

- 干净 `ACCOUNT_DIRECTORY=1` / `=0` 各跑 `make all check` 与真实 SeaBIOS/OVMF TCG smoke；链接 5/0 个提供者符号，无外置命令。预期的非法开关被拒。首轮 freestanding 失败为 LLVM 自动生成的未提供 `memcmp` 引用；改显式定长比较后通过，详见 `build/first-link.log`、`build/freestanding.log`。另保存外部审查脚本初轮模板初始化错误 `build/first-harness.log`。
- 真实 Rust 目录对象 + C ASan/UBSan 夹具（Rust 未插桩、LSan 关闭）：四组，包括空默认、两个域名称/数字共享、按名/数读、拷贝不改原表、20 个版本/代次/行与组关系负例、8+8 行与最长名称边界、拒绝保留以前配置、退休后 2,048 次复用。未使用真实账户数据。
- 外置测试工作树唯一测试性 Shell 命令不进主仓。在同样的 Q35 单核 256 MiB TCG 中，两固件均验证四组目录/负例/注册表生命周期，原 `whoami` 仍 `kernel-shell`。关闭模块的正式二进制也各验证一次原 hostname、env、sched、正常关机。独立四轮 QMP IDE/Virtio 写字节、写次数、flush 均零，Virtio 合成盘 SHA 相同。项目标准 smoke 本身包含临时盘读写还原及预期 #UD，不以本结论覆盖。无联网或真实设备，未构建 ISO/USB。
- 32 张通过运行的真实 QMP 截图，28 张标准 smoke，4 张独立运行。首次 SeaBIOS 夹具已通过四组，但外置观察器未转义标记中的加号导致读日志超时，另保留当次串口和故障截图（`first-guest/`）；修复匹配后只重跑夹具，源代码和二进制不变。代表 `guest/*-probe-tty.png`（目录验证与原 TTY）、`guest/*-off-tty.png`（关闭后原 TTY）。工具版本及固件指纹见 `build/tools.log`，固定存档工具以 Makefile 校验。

复现：从干净同 SHA 源工作树运行 `bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"`。OUT 是新证据输出目录，PROBE 是独立干净同源码工作树，CACHE 是 Makefile 固定工具缓存。再执行 `bash "$E/tools/host.sh"`、`python3 -B "$E/tools/review.py" "$PROBE"`，然后顺序运行：

```sh
for fw in bios uefi; do
    python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" "$PROBE/build" probe
    python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" build/accounts-0 off
done
```

解包后执行 `sha256sum -c CONTENTS.sha256` 及 `python3 -B tools/audit.py` 离线复核。未推送、未打标签、未发版、未触发远程 CI。
