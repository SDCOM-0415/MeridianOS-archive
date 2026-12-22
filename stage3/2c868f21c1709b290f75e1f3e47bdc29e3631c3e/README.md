# 3A-1：单核小对象分级缓存

2026-12-23（UTC+08:00）。受测独立分支基线 `11efb6355835d05ca4a36bdf79897587eb01f1d9`，本地源码提交 `ac651c0af78a6cad4e626b6a991607f00730f0f9`，树 `68ed4ea54c181e8cd8b7f1d74efed8c9dab4deea`。主仓集成提交 [2c868f21c1709b290f75e1f3e47bdc29e3631c3e](https://github.com/KSL-SERVER/MeridianOS/commit/2c868f21c1709b290f75e1f3e47bdc29e3631c3e) 与受测独立分支的完整源码树逐字节一致。

## 结果与证据

- **原版**：干净检出构建 EFI、BIOS、受控 Virtio 测试盘、Live ISO 与 raw USB，`make check`（含 23 项 Python 测试）以及两种固件的 smoke 通过。普通 smoke 包括冷启动、重启、TTY、PS/2、PIT、调度、磁盘恢复和预期的故障诊断。另以 ISO（4608 MiB）和 USB（256 MiB）分别在两种固件上冷启动，`sched` 两轮均回收 4 个线程，`mem` 页计数不漂移。
- **宿主**：遍历 1–4064 字节全部长度，验证每档单个在用对象所在页的其余所有字节偏移都不能用于释放。覆盖空请求、越界长度、双重释放、其他物理页归属、不可访问外来页、保护嵌套和释放失败回滚。17 档各分配 4 页，验证满页、部分空闲页的中间摘链、槽复用及整页回收。用尽 511 个可分配页时只有已有空槽的合适分档成功；另测仅有 4 GiB 以上内存时启用恒等映射前后的分配行为。
- **压力**：固定种子 24 万步混合申请与释放，逐字节核对 120189 个对象，按 16 字节单元检查对象和档内余量均不重叠，定期对照独立模型检查页数、对象数和实际请求字节。此轮未触发 OOM，OOM 由上述单独的耗尽用例验证。
- **专项镜像**：仅在一次性源码副本中加启动探针和 PIT 入口观测。每种固件对 17 档各填满 3 页，合计 1986 个槽；验证空槽复用、物理页耗尽、线程栈申请不足的回滚、真实 IRQ 中拒绝分配/释放/查询、30 个服务线程跨 120 次让出保持数据、退出后至 join 前持有描述符、3 个计算线程被时钟抢占并回收。计算线程未直接调用小堆。Legacy 空闲页 63779 → 63779，UEFI 51828 → 51828。恢复启动后再执行 `mem → sched → mem`，两边也无漂移。

[完整日志与复现脚本](slab-validation.tar.gz) · [宿主](host.log) · [专项](probe.log) · [介质](media.log)  
原版 ISO：[Legacy](bios-iso.png) / [UEFI](uefi-iso.png)；专项镜像：[Legacy](bios-slab.png) / [UEFI](uefi-slab.png)。

## 方法

Linux x86-64 容器，Clang / LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、QEMU 10.0.13。q35 单核、SeaBIOS 或 OVMF、TCG，QMP 核验 KVM 未启用。不接宿主磁盘或网络。专项及 smoke 使用 256 MiB、启动盘副本和受控 Virtio 盘。USB 由 QEMU 固件加载；不代表内核有通用 USB 驱动。屏幕通过 QMP 真实抓取并无损转存 PNG。主仓按完整 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 与逐文件 SHA-256 校验构建工具。

在匹配的主仓源码根目录执行；`E` 指压缩包解出的目录，`OUT` 与 `PROBE` 为两个不同的全新临时目录。需有 Python、Pillow 和项目指定的工具链。

```sh
make --jobserver-style=pipe -j2 all check iso live-usb
sh "$E/host/host.sh"
bash "$E/guest/collect-smoke.sh" "$OUT/smoke" build
python3 -B "$E/guest/media.py" "$OUT/media"
python3 "$E/guest/build_probe.py" "$PROBE"
python3 -B "$E/guest/run_probe.py" "$PROBE" "$OUT/probe-01"
```

`logs/commands.log` 记录实际执行状态；`logs/first-build*` 是未提交初稿的构建，不作为定版证据；`logs/clean-*`、`logs/images.sha256` 和 `smoke/`、`media/` 对应干净原版，`probe-01/` 对应测试镜像。本轮没有失败的内核或断言用例。一次专项运行在命令启动前因环境连接中断，未产生输出，重连后完整执行。QEMU 的 signal 15 来自截图完成后测试脚本主动结束虚拟机；smoke 的 #UD 是预期诊断。构建日志中仅替换了工作区和工具目录前缀。

## 范围

C 侧宿主用例和接口使用 ASan / UBSan，4 GiB 以上场景只用 UBSan（ASan 影子区冲突）；Rust 为同源普通优化对象，未宣称 Rust 已做 sanitizer 插桩。LSan 未启用。页统计按档查询，内部碎片为在用槽总字节减实际请求字节，另有页头和表开销。裸指针没有代次，地址已复用时不能识别旧指针。不清零载荷，不保证 SMP、非屏蔽中断、真机、用户态隔离或长期压力。已核对 README 与决策记录，无需修改阶段或架构决策；更新设计、路线图和阶段手册，未勾选整个 S3-MEM 或 3A-1。
