# 3A-4 / S3-CONFIG：配置快照

2026-12-23（UTC+08），受测源码 `0eca5a1ed9b14991ba3f5bd257bcd93a2ed2d3cc`、树 `a3962c1a01eac6e637a96a497b2044c6dea8d10b`、父 `946a1c67905678d7d1b8babafac5019bc9b38105`。外层归档按主仓正式 SHA，源码哈希见 `build/changed.sha256`。无推送、远端 CI、标签或发布。

**范围**：可信 BSP 控制台服务线程在模块引用期间提交固定大小、经完整校验的内存配置；旧表 ABI 不变。默认 `meridian` / `en-US`。读取返回独立副本，只有区域允许单次查询覆盖，不改变全局设置或既有 TTY。无效、未支持的版本不改前一快照和代次。停止清空记录，重启恢复默认且前进代次。没有启动输入、持久文件格式、读写磁盘调用、账户身份/认证、权限、密钥、执行或公开用户态 ABI。没使用 RAMFS 配置文件，也没有固定文件名。

- 干净检出 `CONFIG_SNAPSHOT=1` 和 `=0` 各跑 `make all check` 及 `make smoke`；有/无提供者分别含 4/0 个链接符号，两种配置的 SeaBIOS 与 OVMF 启动、TTY、键盘串口和调度均通过。非法值 `=2` 按预期拒绝，见日志。没有构建 ISO/USB、运行发布流程或测试安装/真机。既有 smoke 包含临时盘读写还原和 #UD 预期断言；零写入结论来自下述四个独立运行，不概括 smoke。
- 宿主 ASan/UBSan C 夹具（真实 Rust 对象，Rust 未插桩，关闭 LSan）核对缺省、全量替换、非零代次、只读副本、单次区域覆盖、版本和格式拒绝、合法 1/63 字节边界、非法上下文、2,048 次停止和恢复，无部分发布。详见 `host/run.log`。
- 夹具在另一个同 SHA 的工作树加测试命令仅用于验证（`build/fixture.patch`，不进入生产）。SeaBIOS 与 OVMF 各一轮，检验三组断言：成功/副本、非法更新保留、引用持有期间不可停用以及释放后可重启。结合默认的 `hostname`、`env` 和 `sched` 确认 TTY 不读取配置。对 `CONFIG_SNAPSHOT=0` 的无夹具二进制亦分别在两固件重跑 TTY 流程。四轮的 QMP IDE/Virtio 写入操作、写入字节和 flush 均为 0，Virtio 合成盘 SHA-256 一致；NV 变量是私有固件临时副本，不纳入盘统计。无真实磁盘或网络。
- QEMU Q35 单核 TCG，256 MiB；SeaBIOS 1024×768 VBE、OVMF 1280×800 GOP。截图去除元数据，不改变像素，共 32 张原始 QMP 图（28 张默认 smoke，另 4 张独立实跑）；代表图 `guest/*-probe-tty.png`、`guest/*-off-tty.png`。编译器、版本、固件指纹及固定缓存见 `build/tools.log`、各构建日志。

复现：干净受测源码从根目录运行 `bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"`，OUT 是空证据目录，PROBE 是另一个同源码无改动工作树，CACHE 是 Makefile 固定并核验的原始工具缓存。C 夹具单独执行 `bash "$E/tools/host.sh"`。逐次执行：

```sh
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" "$PROBE/build" probe
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" build/config-0 off
done
```

解包后 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py` 可离线复核；完整构建不把这些测试夹具编入正式二进制。
