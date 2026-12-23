# Meridian OS S3-RUNTIME-2：内核私有单向字节管道
- 测试日期 2026-12-23 UTC。基线本地 `1b7141af64fd3a59a4bb35ed7e63290bd2778f86` / tree `818a242991c800e4baca73c9264a5c8fc532050c`。
- 冻结候选 `a575b76c6faaf1fc320d9dde5a07b21259627d78` / tree `6ce1a28ab17952d77a575d9107debcb90b26b8a1`。
- 内核私有可信双端身份、各自不复用的代次；固定的单向字节管道，不是 PTY 或一条 IPC 消息。无公开文件描述符、用户指针、事件绑定、阻塞、默认创建或 Shell 管线。

## 行为与验收
- 最多 8 条静态管道、每条 128 字节；读端与写端身份独立，端代次分别发放、不复用。写接口内联提交 1–64 字节，容量不足整次拒绝，读接口最多返回请求的字节且返回尾部清零。写端关闭后保留缓冲，排空才 EOF；读端关闭即时丢弃、写返回 BROKEN；两端全部关闭才释放槽，旧端无法在复用后访问新数据。
- 只供可信 BSP 内核线程短抢占保护中非阻塞调用。不负责为进程传权、FD 或用户 ABI，不接受用户缓冲区、回调、命令、事件或磁盘。不自动创建、调度等待或改启动、Shell。只抽取了 PTY 已有 128 字节环的复制、回绕及清理逻辑；PTY 仍保有独立主从队列、规范行事务、EOF、模块注册和事件适配，不是用 PTY/IPC 模拟单向管道。
- 固定脚本通过 Make 校验 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。干净默认 `make all check iso`、裁剪 `make all check` 各 23 固定脚本和适用宿主测试，SeaBIOS/OVMF 原版 stock smoke 通过。stock 的可逆 Virtio 写回与独立故意 #UD 不算 Live 零写。产品和外置夹具的 pipe/PTY COFF 对象逐字节相同。裁剪管道后仍保留 PTY；关闭 PTY 时单独编译 pipe 对象，未依赖任何 PTY 符号；非法开关拒绝日志已附。
- 宿主管道 4 组，实际 Rust 加 C ASan/UBSan 边界：错向/错所有者/非法长度、双端过期、96 次耗尽和槽回收、满队列无半写及环内 FIFO；65,000 次确定性读写尝试验证 746,565 字节、7,160 次满拒和 5,830 次暂空。另以当前 PTY Rust、注册表和事件对象重跑上批 10 组 PTY/事件宿主回归。
- 真实 SeaBIOS 和 OVMF 各 8 项 Live、裁剪各 4 项。两个独立内核线程以各自调度器发放的 ID 作可信身份，在实链路发送/接收 4,096 字节，确认先空、写满拒绝、逐字节一致、排空 EOF 和两个已释放代次。夹具的显式互让不表示产品有阻塞管道或事件接线。真实 PTY 的透明输送、规范回显和 EOF，以及普通 COM1/PS2 TTY 原样，裁剪路径也实际调用旧 PTY。
- QEMU TCG x86-64 Q35、一核 256 MiB、无网卡；SeaBIOS/VBE 1024×768、OVMF/GOP 1280×800。Live ISO 只读，另附独立可丢弃的合成测试盘；两块介质 QMP 写字节、写请求、flush 为零且开关机前后 SHA-256 相同。OVMF 变量是隔离副本，无真实盘。未验真机、SMP/KVM、用户态/文件描述符、Shell 管线、事件或阻塞调度。
- 首轮候选 `04b7c4c7a5916de47e5576ab6cb56d949fca4eb9` 在抽取字节环后遗留 PTY 的 RING 编译期别名，`-D warnings` 拒绝。保留原默认/夹具及 PTY 宿主失败日志，删除冗余别名及重复断言后从干净候选重跑所有验收，环模块仍自检容量必须是 2 的幂。

## 复现
`E` 为解包证据，`RUN` 为外置输出（`mkdir -p "$RUN"/{build,host/pty,guest}`），`CACHE` 为上述固定脚本缓存。工具版本和固件校验在 `build/tools.log`。顺序运行 QEMU。

```sh
# 冻结候选的干净产品工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"
bash "$E/tools/pty-regression/host.sh" "$RUN/host/pty"
make BUILD=build/pipe-only PTY_PAIRS=0 build/pipe-only/obj/src/kernel/pipe.rs.obj

# 另一个同源、可丢弃的工作树，仅用于外置夹具
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

解包后可运行 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py`。代表图 `guest/{bios,uefi}-live-pipe-fixture-done.png` 来自实际 QMP，包不携带媒体镜像、构建缓存、工具链或凭据。
