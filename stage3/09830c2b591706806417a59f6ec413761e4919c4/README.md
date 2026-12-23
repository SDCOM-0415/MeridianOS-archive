# Meridian OS S3-EVENT：显式内核 PTY 可读订阅
- 测试日期 2026-12-23 UTC。基线本地 `7552cf38ce8540ca5f4ce56bd14adf3b41c9d75e` / tree `6b3368d1e46d41965ccd5d04287a1bd265d95b26`。
- 冻结候选 `9d89649531265ff23a8193b026c20caf5e54dbfd` / tree `249c886be05268a235da2c0aa3fd24f95d100317`。
- 正式 PTY v1 可选尾接口检查端点所有者、方向及代次，并要求同一身份拥有事件集合。只有显式订阅才报告可读、排空后的 EOF、本端退役/模块停止。不需要持续模块引用；不增写就绪、用户 ABI、默认绑定或 Shell 行为。

## 行为与验收
- 可选 `watch_readable` 尾成员只在 `PTY_PAIRS=EVENT_SETS=1` 时公布；客户端检查表长，只在调用时借用模块引用。同一可信身份须同时拥有端点和事件集合，每端最多绑定一次。对端无法替本端绑定，其他 owner 不能查询事件集合，普通生产者不得给该类型来源伪造电平。
- 环中有已提交字节就可读，读空且对端仍在则撤销电平；对端关闭后，先读已有字节，再看到可读加 EOF。本端关闭或模块停止给旧来源独立的 SOURCE_CLOSED，不以 EOF 冒充，不把旧数据交给新端点。规范输入事务成功后才更新两边电平，未换行从端不可读，有限回显仍能让主端读；失败不发新电平。提交和更新使用原 PTY 外层抢占保护，无后台轮询线程。
- 订阅不持有模块引用或消费者指针。事件所有者可移除来源或关闭集合，供方下次更新/绑定识别标记失效。供方在端点关闭或模块停止时发布终止电平并脱离；事件所有者负责回收旧终止来源。不支持写就绪、多订阅自动广播、登录或用户 ABI。
- 默认、单独裁剪事件、单独裁剪 PTY 三个生产构建通过干净 `all check`（每组 23 个固定脚本测试及适用宿主检查），默认 ISO 和真实双固件 stock smoke 通过；原 smoke 的可逆写回及独立故意 #UD 与 Live 零写分开。产品 PTY/event/timer COFF 与夹具相同；任一裁剪无桥接符号。同目录切换开关会重编桥接对象，Make 默认目标仍是 all。
- 宿主 10 组，C 边界 ASan/UBSan，链接实际 Rust PTY、事件、TTY 输入、模块注册表和定时器产物。覆盖方向/所有者/代次、两端隔离、规范输入事务、重绑/满表、排空 EOF、模块停止/重启、受控调度通知及复用；宿主模型不当成真实切换。
- SeaBIOS/VBE 与 OVMF/GOP 的真实 Live 各 14 项。空读不唤醒，真正的等待线程在同一集合分别被正式 PTY 与已有正式定时器唤醒，等待截止和 timer 可读独立。错误方向写入保持挂起，正确写入唤醒，排空撤销；真实模块停止唤醒旧来源，重启的新端点为空。两类裁剪在每种固件各 4 项，证实无事件时原 PTY v1 仍传输、无 PTY 时正式 timer 可用；普通 COM1/PS2 均回归。
- QEMU TCG x86-64 Q35、一核、256 MiB，无网卡；SeaBIOS 1024×768，OVMF 1280×800。Live ISO 只读，另附可丢弃的合成测试盘副本。两介质 QMP 写字节、写请求、flush 零，前后 SHA-256 相同。OVMF 变量是临时副本，未访问真实盘。未验 SMP、真机、KVM、用户态 PTY/文件描述符、IPC/文件通知或可写就绪。
- 外置夹具首轮内联过多，Live PE 1,038,336 字节，超过 BIOS 已有上限 1,031,680；留存原始失败构建及大小。仅限制夹具辅助函数内联，缩至 1,027,072 字节后重跑全部固件验证，不改产品、固定工具、BIOS 上限或测试用例。产品自身干净构建未遇此限制。

## 复现
`E` 为解包的证据，`RUN` 为外置输出（`mkdir -p "$RUN"/{build,host,guest}`），`CACHE` 为 Make 校验的固定脚本缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。工具和固件校验值见 `build/tools.log`；每次只运行一个 QEMU。

```sh
# 候选干净产品工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/matrix.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"

# 另一个候选同树的可丢弃干净工作树
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for variant in cut nopty; do
  for fw in bios uefi; do
    python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/$variant" "$variant"
  done
done
```

在解包目录运行 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py`。代表图 `guest/{bios,uefi}-live-event-pty-done.png` 来自实际 QMP 截帧。包内无媒体镜像、构建缓存或凭据。
