# 3A-4 / S3-RUNTIME-3：内核双向 PTY 字节流

受测源码 `68ce42329484345d9011b62b83bc65c6888c59f0`、树 `6b3b3dfdd95d83946cbb30a86ffcaf0b142b4922`、本地父 `2928737ffaf334cad9c9ebd7dba869baeba2acb6`。2026-12-23（UTC+08），仅本地构建验证，正式归档按主仓最终 SHA。源码变更文件哈希见 `build/changed.sha256`。没有推送、远端 CI、标签或发布。

**范围**：可选静态模块，单核可信内核线程，最多四对端点、各方向 128 B 接收环、每次操作 1–64 B。可信所有者、方向与单调代次一并检查。满或空间不足时不部分写；空但对端还活着返回 EMPTY，关闭侧已提交内容由另一侧排空后才读到 EOF，不能再向关闭侧写入。关闭丢弃发往自身的数据，两端都关后释放槽；停止服务清理全部队列，重启不复用旧代次或数据。无用户权限、终端行规程、设备节点、作业控制、会话/PID、POSIX 兼容或登录，不接入真实 TTY、原 Shell 或用户态。

- 干净检出默认与 `PTY_PAIRS=0` 各运行 `make all check`、真实双固件 `make smoke`。链接符号数 6/0，产品均不含外置测试命令。非法 `PTY_PAIRS=2` 预期拒绝，原始首轮日志保留。smoke 的临时盘读写还原和 #UD 是既有预设回归；零写盘结论适用于下述独立四轮。未构建 ISO/USB，未测真机。
- 宿主夹具用真实 Rust 对象（Rust 未插桩），C ASan/UBSan、LSan 关闭，覆盖双向交错、环绕与写入原子性、错误所有者/方向、空满、长度边界、关闭/EOF/陈旧句柄、四槽容量以及 2,048 次有数据的模块停止和重启。详细见 `host/run.log`。
- QEMU Q35 单核 TCG，256 MiB；SeaBIOS 1024×768 VBE、OVMF 1280×800 GOP。独立工作树临时加入验证命令，仅用于夹具，不进入产品。每固件验证同一组边界，且两条实际内核线程收发 4,096 字节，对端关闭后 EOF，模块引用阻止停用，停用重启后拒绝旧代次。另从真实关闭配置各启动一台，确认原 hostname、env、sched、TTY 和关机未变。四轮 QMP IDE/Virtio 写字节、操作、flush 均为 0，Virtio 挂盘 SHA 未变。固件 NVRAM 为私有临时副本，未使用真盘或网络。
- 32 张 QMP 原始 PNG，28 张项目 smoke，4 张独立实跑。其中 `guest/*-probe-tty.png` 显示五组断言和原 TTY，`guest/*-off-tty.png` 显示关闭模块后的 TTY。固件与编译器信息见 `build/tools.log`。固定工具按 Makefile SHA 校验。

复现：从受测干净源码根目录，使用 `bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"`，OUT 为空输出目录、PROBE 为独立同 SHA 干净工作树、CACHE 为锁定缓存。另运行 `bash "$E/tools/host.sh"` 与 `python3 -B "$E/tools/review.py" "$PROBE"`，再顺序运行：

```sh
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" "$PROBE/build" probe
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" build/pty-0 off
done
```

解包后用 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py` 复核。
