# Meridian OS S3-RUNTIME-2：内核私有管道描述符
- 测试日期 2026-12-23 UTC。基线本地 `a575b76c6faaf1fc320d9dde5a07b21259627d78` / tree `6ce1a28ab17952d77a575d9107debcb90b26b8a1`。
- 冻结候选 `6f145d7987b5e5dd56e71e818487112082255386` / tree `7457d80723e38b93ad45c7769ac07448e3bf9332`。
- 只对可信内核，同一抢占保护内为新建的真正管道保留两个描述符槽。不导入原始端，不提供用户 FD、移交、继承、复制、VFS/设备或自动等待。

## 行为与验收
- 内核私有表有 12 个共享槽，读写端由不同可信身份拥有。每次创建在同一抢占保护内选出两个空槽，然后向既有单向管道后端开新对；任一槽不可用、后端满或上下文拒绝，不发布半对、不泄漏后端。原始入口和描述符自有后端归属互斥，即使编号相同也不能把原始句柄当作描述符后端使用或重复关闭它。
- 原管道承担读写语义：最多 64 字节内联原子写，满不半写、空不伪造 EOF，关写后先排空再 EOF，关读后写端明确断开。描述符核对范围、身份、方向和未复用代次；成功关闭先关闭底层一次，再收回槽，旧描述符立即失效，即使对侧仍活。失败不吞掉该描述符。
- 只有可信 BSP 线程使用。无运行时卸载或关闭活对象的开关，不导入原始句柄、不移交/继承/复制、无用户指针、用户态 FD ABI、PTY/VFS/设备分派、权限推断、等待、默认创建、Shell/boot 或真实磁盘访问。原始管道 API 与 PTY 模块仍独立。
- 由 Make 验证固定缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。默认与 `PIPE_FDS=0` 干净 all/check 各 23 个固定脚本测试；默认合法 ISO、SeaBIOS/OVMF 原版 stock smoke 通过（原可逆 Virtio 写回和故意 #UD 单列）。产品和夹具 pipe/PTY 对象逐字节一致，裁剪只去除描述符而保留 raw/PTY；同目录重编切换、`PIPE_PAIRS=0` 隐含裁剪、矛盾及非法开关被拒均验证。
- 宿主 5 组实际 Rust 及 C ASan/UBSan 边界，用一空槽和实际底层全占满覆盖两类回滚，测试方向/所有者/代次、关闭及恢复。160 轮反复回收，48,000 次确定性读写尝试实核 552,962 字节、5,244 次满拒、4,337 次暂空。再以启用描述符的当前对象重跑原 raw 管道 4 组。模拟内层守卫失败时原描述符不丢，明确只是宿主模型。
- 真实 SeaBIOS 和 OVMF 各 9 项 Live、裁剪各 4 项。两个独立内核线程用真实调度器 ID 分别持描述符，交付 3,072 个核对字节，实测背压、EOF、过期。真实 raw 与 PTY（透明、规范回显、EOF）与 COM1/PS2 双路径保持，裁剪也实际验证 raw/PTY。夹具互让不是产品有自动等待。
- x86-64 QEMU TCG Q35、一核、256 MiB，无网卡。SeaBIOS/VBE 1024×768、OVMF/GOP 1280×800。Live ISO 只读，另附独立可丢弃合成盘；两介质 QMP 写字节、写请求、flush 零，前后 SHA-256 相同。OVMF 变量仅临时副本，无实盘。未验真机、SMP/KVM、用户态 ABI 及通用文件描述符。
- 首轮只有外置夹具 Live PE 为 1,034,240 字节，超原 BIOS 上限 1,031,680；原始失败与大小保留。缩减夹具断言文本并将诊断入口移出内联，PE 1,027,072，重跑，不改产品、测试向量、固件或上限。干净产品构建未失败。

## 复现
`E` 为解包证据，`RUN` 为外置输出（`mkdir -p "$RUN"/{build,host/raw,guest}`），`CACHE` 为经过校验的上述固定脚本缓存。工具版本及固件 SHA 在 `build/tools.log`；每次只启动一个 QEMU。

```sh
# 候选干净产品工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/options.sh" "$RUN"
bash "$E/tools/host.sh" "$RUN/host"
bash "$E/tools/raw-regression/host.sh" "$RUN/host/raw"

# 另一个同树的可丢弃工作树，外置夹具
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

解包后执行 `sha256sum -c CONTENTS.sha256`、`python3 -B tools/audit.py`。代表图 `guest/{bios,uefi}-live-pipe-fd-done.png` 系真实 QMP 截帧。包不包含 ISO、磁盘、构建缓存或凭据。
