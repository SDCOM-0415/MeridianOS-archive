# Meridian OS S3-EVENT：一个内核所有者等待多个事件源
- 2026-12-23 UTC。基线本地 `1f2f25c88bbab590bc54ae873749dd8bd0204480` / tree `51ce7277705abf1acabd4c17dca4a0d23f656f42`。
- 冻结候选 `118510655472d089717d3defc51af464f45e9e16` / tree `95e337637e97348202cc28a79cd5e0049087b8bd`。
- 单一可信内核所有者，可在事件集合上阻塞，支持绝对 PIT 截止、取消与关闭。真实调度器和 PIT 由双固件外置夹具验证；夹具中才有受控 IPC 与定时器接线。产品不加自动接线、用户态 ABI 和文件通知。

## 行为与验收
- 仅可信 BSP 内核线程；每个集合最多一个等待者。已有就绪/完成立即返回旧 poll 结构（FIFO 最多一次出队），没有事件才以同一次抢占保护完成检查、登记与 park。固定槽字段是调度队列键，真实线程 ID 和集合代次共同约束生命周期；共享 Rust 借用不会穿过 park，关闭和复用不传播到旧等待者。抢占保护层级不对、IRQ/错误上下文或控制台服务入口拒绝等待。任何可能让生产者无法运行的锁/资源不得带进等待。
- 初次检查按原 poll 语义，已挂起的事件优先于到期；一旦真正 park，由调度器决定通知、PIT 截止或取消谁胜，迟到的完成仍留在 FIFO。及时唤醒但晚于截止获得 CPU 仍可取走尚存在的事件；如果已由同所有者其他线程取走或已撤回，则从原截止重查或重新挂起。取消只取消当前仍挂起的调用且不吃掉任何事件，无预存取消；关闭先醒旧线程并作废该集合，恢复前已关闭返回 CLOSED，即便原槽已由别的等待重新占用。poll 的非阻塞语义和原状态数字保留。
- 按主仓固定存档工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 校验。干净默认 `make all check iso` 和裁剪 `make all check` 均通过，各 23 个固定脚本测试与适用宿主自测。原版 SeaBIOS/VBE、OVMF/GOP stock smoke 均通过；stock 既有受控 Virtio 写回自测与独立故意 #UD 仍执行，不计入下述零写验收。产品与临时夹具的 `event_set` COFF 字节相同；裁剪（`EVENT_SETS=0`）不含新旧事件入口。
- 宿主测试 10 组：C 测试边界开启 ASan/UBSan，调用实际 Rust 产物，使用确定性调度模型隔离时点。覆盖原容量/FIFO/所有权、提前返回、重复通知/二次等待者、临界超时、取消后补发、通知被取走后重新 park、在旧调用返回前将固定槽交给新线程、非法调度返回。边界的真假调度按本包分别报告，不把模型当作真实切换。
- SeaBIOS/OVMF 的真实 QEMU Live 各通过 12 项，裁剪各 4 项。实际等待线程至少经历 4 个 PIT tick 无新的调度次数；夹具工作线程通过原 IPC 端点提交受控消息后显式通知可读，独立真实 PIT 定时器回调提交完成；用真实调度器验证超时、已被排空的通知、取消、关闭和同槽复用，新线程不得由旧集合唤醒。正常 COM1 和 PS/2 TTY 回归。产品没有夹具，没有 IPC/PTY 自动通知、跨进程等待、公开 ABI、用户指针、文件通知或磁盘/设备权限变化。
- 容器 x86-64，QEMU TCG/Q35、一核、256 MiB、无网卡。SeaBIOS/VBE 1024×768，OVMF/GOP 1280×800；工具和固件哈希见 `build/tools.log`。Live ISO 只读，另附独立可丢弃合成测试盘；QMP 两介质写入字节、写请求、flush 均 0，开关机前后 SHA-256 一致。没有访问真实磁盘；OVMF 变量是临时副本。没有验证真机、SMP/KVM、CPU 高优先级线程规模化压力、真实用户态或整个 S3-EVENT。
- 首轮 SeaBIOS 内核各项均到达 `EVENT WAIT DONE` 并正常关机，但外置采集脚本尾部仍查上一批旧的 `EVENT PASS:` 标记，触发主机断言错误。保留原失败日志、COM1/COM2/QMP 和实图；仅改脚本匹配 `WAIT PASS:` 后重新完整运行，产品候选未变。

## 复现

`E` 为解包的证据目录，`RUN` 为新的外置复现输出目录（先 `mkdir -p "$RUN"/{build,host,guest}`），`CACHE` 为上面的固定脚本缓存。使用本包给定的工具版本，在两份候选同树的干净工作树中分别执行：

```sh
# 干净产品工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"

# 另一个可丢弃工作树，仅用于 QEMU 测试，不得提交其中的夹具
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

可在证据目录运行 `sha256sum -c CONTENTS.sha256`、`python3 -B tools/audit.py`。代表截图 `guest/{bios,uefi}-live-event-wait-done.png` 为 QMP 当场截帧，PNG 无损保存。包中不带镜像、缓存、工具链或凭据。
