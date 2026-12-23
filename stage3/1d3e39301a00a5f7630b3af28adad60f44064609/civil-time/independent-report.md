# 3A-4 / S3-TIME-4：固定偏移公历转换

受测提交 `2928737ffaf334cad9c9ebd7dba869baeba2acb6`、树 `a20b84ba595c1e9320d5930acc8424daa942ec34`、本地父 `0eca5a1ed9b14991ba3f5bd257bcd93a2ed2d3cc`。2026-12-23（UTC+08），源码哈希在 `build/changed.sha256`；主仓最终归档按发布源 SHA。无远端推送、标签、CI 或发布。

内部纯函数 `os_time_civil_v1` 使用与既有时钟相同的名义 UTC Unix 纳秒 `[0, INT64_MAX]`，保留不可用哨兵。固定偏移 −840 至 +840 分钟，向东为正；能跨日并显示偏移后的 1969-12-31，也能转换上界至本地 2262-04-12。输出 ISO 星期、公历年/月/日、原 24 小时值及调用方明确请求的 12/24 显示字段，不存储设置。无效或不可用仅返回错误码，其他字段全零。可裁剪，不改变原 `date`、`date rtc`、超时、默认启动、账户或其他系统状态；仅整理共享公历月长/闰年辅助函数。没有 IANA tzdata、DST、NTP、闰秒、地区字符串格式化、文件格式或用户态 ABI，S3-TIME-4 未完成。

- QEMU Q35 TCG 单核、256 MiB；SeaBIOS 1024×768 VBE、OVMF 1280×800 GOP；不联网、不接宿主真实盘。构建工具由固定缓存按 Makefile 校验。两开关各自干净 `make all check`、双固件 smoke；裁剪符号审计 0/1 个转换符号，无测试命令。非法 `CIVIL_TIME=2` 是预期拒绝，保存首轮日志。未构建 ISO/USB，未测真机、KVM 或网络授时。原 smoke 自带临时虚拟测试盘读写复原与独立 #UD 预期诊断。
- 宿主链接实际 Rust 无状态对象，经独立 Python datetime 对照 336,640 项（每天午夜的三种偏移及 16,384 个固定随机样本），另 70 个上下边界与时制向量、10 个非法/缺失边界。未对 Rust 插桩；`nm -u` 校验无外部调用。详见 `host/run.log`。
- 在同 SHA 的外置夹具工作树增补测试命令（不能进入生产），各固件核对 1969 年倒退、2000 闰日、2100 非闰年、纳秒纪元上界、星期、12h 午夜/正午、无效参数返回零值。启用及关闭的独立来宾均重新运行原 `date`、`date rtc`、`sched` 与正常关机。四轮 QMP 证明 IDE/Virtio 写请求、字节和 flush 都为零，Virtio 合成盘 SHA 不变；这不是对标准 smoke 的零写承诺。
- 32 张真实 QMP PNG，28 张标准 smoke，另 4 张独立探针和关闭配置；代表 `guest/*-probe-tty.png`、`guest/*-off-tty.png`。实际截图、串口和摘要均附。

复现：从干净源码根目录运行 `bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"`（OUT 为空目录；PROBE 为无改动同 SHA 工作树；CACHE 为项目固定缓存；E 为证据根）。再运行 `bash "$E/tools/host.sh"`、`python3 -B "$E/tools/review.py" "$PROBE"`：

```sh
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" "$PROBE/build" probe
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" build/civil-0 off
done
```

解包后可运行 `sha256sum -c CONTENTS.sha256`、`python3 -B tools/audit.py` 离线复查。
