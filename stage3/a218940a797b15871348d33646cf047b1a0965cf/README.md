# Meridian OS S3-INIT：内核私有服务顺序状态（不执行）
- 测试日期 2026-12-23 UTC。基线本地 `abc93a83c24a8bc63cc2d2ede4208d59ddfa99b2` / tree `68268cfff2e1efea7c0ac107a80cafd66329c0d0`。
- 冻结候选 `1b7141af64fd3a59a4bb35ed7e63290bd2778f86` / tree `818a242991c800e4baca73c9264a5c8fc532050c`。
- 基于原受限规划器，每个会话同期只有一个认领。成功/失败由可信调用者按值报告；组件只维护实际确认前缀、回退次序及历史，不能执行服务。

## 行为与验收
- 可信 BSP 内核线程按值提交原 v1 提案，使用同一验证器，只有在没有活动/在途编号时替换。四个会话中每个同期一认领；运行代次和票据再核对编号、方向与调用者。旧运行即使编号和票号完全相同，也不能确认新运行。重复、过期、错误身份或不在该步骤的报告不会修改状态。
- 正常启动由计划顺序列出，只有可信确认才登记为已启动。失败或取消不再列未认领的启动；若仍有认领，状态保持在途，等待有效回报（API 本身不阻塞）。取消后迟到的成功也纳入逆序清理；启动失败只清理确认成功的前缀。启动失败报告要求调用方已确定未启动，未知结果不能猜测。停止失败留住该项及其依赖，只有显式请求后才重试同项并发新票，不默认重试或启动任何东西。
- 最近一个完整且未取消的计划单独保留为历史，失败、取消及停止不会改写；历史不代表这些服务当前仍运行。活动步骤、尚待启动计划或未清理项阻止释放，释放后槽可复用且旧会话永远失效。接口只记录由调用方给出的数据；没有 PID 1、进程或服务动作、路径、权限、自动启动、运行时监管/恢复、调度等待或持久化，S3-MOD 注册表不改。
- 固定工具 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 经 Make 核验。干净默认 `make all check iso`、裁剪 `make all check` 各 23 个固定脚本测试及适用宿主自测。SeaBIOS/OVMF 原版 stock smoke 通过；stock 原有受控写回和故意 #UD 不计入 Live 零写。夹具和产品状态对象逐字节一致，唯一未解析符号是 memcpy/memset 和 BSP guard。两份裁剪同时去掉 planner/order 入口，原模块注册表保留。非法构建开关拒绝记录已保存。
- 宿主 6 组用实际 Rust 对象和 C ASan/UBSan 边界，覆盖部分成功后回退、停止失败、晚确认、取消/重试、释放与同槽复用；1,800 条不同启动前缀和结果序列与独立成功前缀核对。SeaBIOS、OVMF 实际 Live 各 9 项，裁剪各 4 项；在客体内真实调用数据 API，额外运行 32 条合成取消序列，并核对调度线程计数及回收计数未变；没有执行任何服务。两路普通 COM1 与实际 PS/2 TTY 回归。
- QEMU TCG x86-64 Q35、一核 256 MiB，无网卡。SeaBIOS 1024×768、OVMF 1280×800。Live ISO 只读且另有可丢弃的合成测试盘，两介质 QMP 写字节、写请求和 flush 均零，运行前后 SHA-256 一致。OVMF 变量用隔离副本，未访问真实盘。正式宿主与固件测试无意外失败，预期的拒绝及非法配置均留证。未验证真实服务执行、用户态、并发多在途、真机/SMP/KVM 或完整 S3-INIT。

## 复现
`E` 是解包后的证据，`RUN` 是外置输出（`mkdir -p "$RUN"/{build,host,guest}`），`CACHE` 为 Make 验证的固定缓存。工具版本和固件哈希在 `build/tools.log`；每次只启动一个 QEMU。

```sh
# 干净产品工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"

# 另一个同树、可丢弃的工作树，仅用于测试夹具
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

解包后运行 `sha256sum -c CONTENTS.sha256` 与 `python3 -B tools/audit.py`。代表图 `guest/{bios,uefi}-live-service-order-done.png` 是真实 QMP 截帧，归档不含媒体镜像、缓存、工具链或凭据。
