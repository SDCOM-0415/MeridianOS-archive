# S3-EVENT：显式 RAMFS 普通文件原子提交通知

源 113984a76b62fccb2acf849a303652c0a52b55df，树 a26678b5c4754063e8e6af8925f5670f006f9f9f，父 3e0dace0c081b06b4a5f9fd21461c3153bb6b00c。时间、固定工具见 build/tools.log。持久 x86-64 执行机，QEMU TCG，无真实器件、KVM、远程 CI 或发布。

可信串行 VFS 服务按事件集合所有者显式选择一个规范 RAMFS 文件路径，可在创建前绑定。只有通过旧 VFS 原子创建、替换、覆盖或追加路径且成功后才设置类型化 READABLE。写回原后端结果，不因通知错误将已成功写入报告为失败；外层短 guard 持续到文件提交、版本/提示更新和 VFS 锁释放全部完成。接收方从订阅查询版本，再用正常 RAMFS 只读描述符重新读取；迟到的旧版本不能清除最新通知，已打开旧描述符保持不可变。只有提示，没有文件内容、路径、版本或授权进入事件队列。RAMFS 或 VFS 停止各自发送独立 SOURCE_CLOSED；事件集合、来源删除、复用及版本饱和与新订阅隔离。未覆盖任一其他写入口、删除、重命名、目录或持久后端，不保证未覆盖操作后文件仍存在。无自动订阅、Shell/boot 变更、新命名空间、用户态、执行或持久化。

## 复现

1. 在精确源码树的干净检出，按 Make 固定 SHA 缓存测试工具。分别以默认、RAMFS_NOTIFY=0、EVENT_SETS=0 执行 make -j3 --jobserver-style=pipe BUILD=BUILD OPTIONS all check 和 make BUILD=BUILD OPTIONS smoke。用 tools/screens.py 实际从旧 harness 的 QMP 抓屏无损转换；stock 原版仍做隔离 Virtio 写后恢复，下面专项 Live 不写盘。
2. 从该源码执行 bash tools/host.sh EVIDENCE，实际链接 VFS、RAMFS、事件集合与定时器。宿主受控串行/调度 shim，只对合成材料，覆盖实际写、旧 FD、某目录无效、忙编辑、超长、错误 owner、队列与级别、跨来源隔离、1,024 次复用。无全量文件监听或原生应用运行。
3. 同树独立干净检出执行 bash tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。只在临时 main 纳入可信服务泵探针；没有产品命令或真实根卷调用。依次使用 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|notify-cut|event-cut。真实工作线程等待，按调度状态确认已 park；无效、忙和其他路径不唤醒，匹配的原子提交唤醒。遵守现有 ABI：由同一所有者的串行服务代实际等待工作线程重读，未将 RAMFS FD 调用扩展到 worker。正常 Shell pin 前对 RAMFS 实际 stop，正常 pin 后证明拒绝强停，再对 VFS 实际 stop 让 worker 得独立关闭，显式重绑验证复用。实际 COM1、PS/2 与两 VT 查旧工具和 RAMFS 输出。QMP 查只读 ISO 与合成 scratch 写/flush 为零、到提示符后无额外读、两盘 SHA 不变。
4. 对解包证据执行 sha256sum -c CONTENTS.sha256 和 python3 -B tools/audit.py。

首轮：文档草稿将换行插成字面转义；内核首次链接因切片比较生成未提供的 memcmp 而失败，改为有界逐字节比较，无需新增内核库。首轮真实 UEFI 开机被静态注册表拒绝：为 RAMFS 增加停止回调时缺少与之成对的初始化回调。终版仅校验原有 TTY 依赖，无默认监视；保留错误串口和真实 panic 帧。归档首轮也按保守方式拒绝了合成负例路径文本（见 failures/），核实只属于访客的拒绝输入后细化脱敏规则。专项首轮误在 Shell 已持有 RAMFS lease 时尝试实际 stop，正确拒绝；保留失败并只将外置 RAMFS stop 探针移到正常 lease 前。原始结果保留，不把失败视为通过。
