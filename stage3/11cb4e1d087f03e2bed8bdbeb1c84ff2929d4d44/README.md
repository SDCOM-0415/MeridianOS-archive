# Meridian OS S3-EVENT：内核私有非阻塞事件集合
- 2026-12-23 UTC。基线本地 `f9f8a2de00b876ba502d32b8735626edd6eb2b6b` / tree `3ff914e59e7851d3c48dba55cc20ab29db540ebc`。
- 冻结候选 `1f2f25c88bbab590bc54ae873749dd8bd0204480` / tree `51ce7277705abf1acabd4c17dca4a0d23f656f42`。
- 这是可裁剪、可信内核使用的就绪快照和定长完成队列，不含阻塞多对象等待、唤醒登记、用户 ABI、时钟配置或自动来源接入。只有外置验收夹具桥接既有 IPC 与定时器；正常产品不会执行夹具。

## 已验证

- 私有 v1：4 个集合，每集合 8 个来源及 8 条完成。可信所有者负责登记和移除；可信生产者报告完整就绪位，或提交含自身请求号及结果码的完成。一次拉取返回所有就绪来源，同时最多取走一条按提交顺序保留的完成；拉取就绪不消费数据，也不保证随后的 I/O 成功。满时拒绝新完成、不覆盖已有条目；由生产者保留请求并重试。关闭/移除按约定撤销和清空，旧标记的后续调用拒绝；中间电平变化可合并。空拉取按绝对单调 PIT tick 区分 EMPTY 和 TIMEOUT，挂起事件优先于过期，无截止时间不会睡眠。不承诺排队等待或唤醒，因此没有睡眠/通知竞态的新增承诺。
- 主仓干净检出：默认 `make all check iso`、裁剪 `make all check`（`EVENT_SETS=0` 且关闭 Shell 可选工具、文件、语言、安装器）；两份 `check` 的固定脚本各 23 项，并运行适用宿主检查。默认 stock `make smoke` 在实际 SeaBIOS/VBE 和 OVMF/GOP 上通过；它保留原本受控 Virtio 写回非常规 smoke 和独立异常用例，不和下述 Live 零写混算。还通过 COFF/链接 map 验证：未改的产品事件对象与夹具逐字节一致，裁剪构建没有该对象和入口符号，非法开关值拒绝。
- 外置宿主夹具（C 边界开启 ASan/UBSan，Rust 为实际编译产物）：5 组成功和拒绝向量。包括多来源全量快照、独立完成 FIFO、不能覆盖、闭合和过期标记、错误所有者/生产者、128 轮耗尽及复用静态槽、绝对期限等于/晚于和饱和边界、禁止上下文无副作用。首次夹具把直接读取时钟也误当作受 guard 操作，次轮把实际 4 次受 guard 的读取误记成 5 次，失败照实留档。符号检查首次采用容器未安装的 `llvm-nm`、首次打包脚本缩进错误，也均留档；用 GNU `nm` 核验相同对象和镜像，无产品调整。
- 外置夹具只在另一个临时工作树调用新接口。真实 cooperative worker 向既有 IPC 端点提交消息后由夹具显式更新可读位；控制台从真实 PIT 获得到期，在既有定时器回调中由夹具显式提交一条完成。一次 poll 同时看到两种状态，之后确认完成只取一次、IPC 消息在原端点正常收取、来源与 worker/定时器/IPC 资源归还。产品没有这些自动生产者接线、后台调度调用、IRQ 路径、用户指针、syscall 或文件系统通知。
- QEMU TCG x86-64 Q35、一核、256 MiB、无网卡。SeaBIOS 1024×768 和 OVMF 1280×800 各 11 项 Live、各 4 项裁剪；普通 COM1 与实际 PS/2 输入回归均通过。Live 固定 ISO 为只读，另附可丢弃的合成测试盘副本；QMP 两块介质写入字节、写操作、flush 均为零，运行前后 SHA-256 一致。未访问真实磁盘；OVMF 自身使用隔离的临时变量镜像。未验证真机、KVM、SMP、端到端用户态、阻塞等待、PTY/文件/设备正式接入。

## 复现

工具版本和固件校验值在 `build/tools.log`。如已解包检查点，`E` 指向证据目录；`RUN` 指向一个新的外置输出目录，先 `mkdir -p "$RUN"/{build,host,guest}`。用按主仓 Makefile 校验的固定工具缓存 `CACHE`（完整 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`）；保持每次运行只启一个 QEMU。注意 `fixture-build.sh` 仅用于可丢弃测试工作树，不是产品构建入口。

```sh
# 在一份候选的干净工作树内
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"
# 再在另一份同提交的干净临时工作树内
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

可在证据目录运行 `sha256sum -c CONTENTS.sha256`、`python3 -B tools/audit.py`。代表截图 `guest/{bios,uefi}-live-event-fixture-done.png` 和同目录裁剪/TTY 回归图均来自 QMP 原始画面，PNG 按像素无损保存。未携带 ISO、磁盘、缓存或凭据。
