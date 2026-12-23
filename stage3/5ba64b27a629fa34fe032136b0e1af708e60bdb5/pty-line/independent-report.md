# 3A-4 / S3-RUNTIME-3：内核 PTY 最小规范行模式

受测提交 `c5488ad2aa1ef8a433228a1b1e231340cac6167a`、树 `94c90a492772228b2d6075ce709f748a3a36aee6`、父提交 `68ce42329484345d9011b62b83bc65c6888c59f0`。2026-12-23（UTC+08）。源码变更哈希见 `build/changed.sha256`。正式归档按主仓最终 SHA；无推送、远端 CI、标签或发布。

**范围**：既有内核私有 PTY 的可选表尾，旧接口前缀不变。每对仍默认原始透传，只有从端可信所有者能选择最小行模式及可选回显。复用原 TTY 分类器和定长编辑器，接受可打印 ASCII、BS/DEL、CR/LF，各换行独立提交，不合并 CRLF。暂存最多 127 字节；正常回显原字符、有效擦除回显 BS 空格 BS、提交回显 LF。整次主端写入要么同时发布编辑、完成行和回显，要么三处不变。切换到不同模式或关闭时清除未提交内容；同模式重设保留，已提交字节仍可排空再 EOF。无完整 POSIX、Unicode、信号、作业控制、设备节点、登录、用户态接口或执行行为；原终端、Shell、默认启动不改。

- 两种开关各干净 `make all check` 和真实 SeaBIOS/OVMF 双链 smoke；模块启用/禁用分别 7/0 个链接符号，生产不带夹具。第一轮 all/check 成功，外置符号统计漏匹配含下划线的 `set_input` 后停止，修复脚本并顺序重跑，源码未改。保留首轮日志 `build/first-*`；非法构建开关预期拒绝。标准 smoke 包括项目原有临时盘读写还原和 #UD，零盘写结论仅限下述独立四轮。未构建 ISO/USB，未测真机。
- 宿主真实 Rust PTY + 原 TTY 编辑模块，C ASan/UBSan，Rust 未插桩、LSan 关闭。七组测试：旧 RAW、双向环、所有者与代次、关闭排空，最小行/回显，以及末尾无效字节、echo/接收区末尾容量不足下完整回滚、127 字节边界、模式切换清理、待提交内容关闭，以及 2,048 次携带已提交流量的模块停止和复用。
- 外置来宾工作树仅临时加入测试命令。每固件验证 8 组，含旧表大小引用、原双向流、生命周期、两个内核线程输送 4,096 字节与行模式；清理测试包含重启时同时存在暂存行和回显。另分别从关闭模块的正式二进制测试 TTY，原 hostname/env/sched/关机通过。四轮 QMP 对 IDE/Virtio 的写字节、写操作和 flush 均为零，测试 Virtio 小盘 SHA 前后相同。QEMU Q35/TCG 单核 256 MiB，BIOS VBE 1024×768、OVMF GOP 1280×800，无网卡/真实盘。固件私有变量副本不作为测试盘计数。
- 32 张实际帧缓冲截图，28 张既有 smoke、4 张独立启用探针与关闭配置。代表 `guest/*-probe-tty.png`、`guest/*-off-tty.png`。夹具补丁、串口日志、QMP 和哈希均在包内。

复现：从同 SHA 干净源码执行 `bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"`（E 为证据目录；OUT 为空目录；PROBE 为同源码的干净工作树；CACHE 为按 Makefile 锁定并校验的下载缓存）。再运行 `bash "$E/tools/host.sh"`、`python3 -B "$E/tools/review.py" "$PROBE"`，依序执行：

```sh
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" "$PROBE/build" probe
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" build/pty-0 off
done
```

解包后可执行 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py`。
