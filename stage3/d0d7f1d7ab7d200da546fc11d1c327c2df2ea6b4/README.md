# 3A-2 / S3-IPC 与 S3-EVENT：可信内核 FIFO 接收就绪

- 候选 0f5db5281a6aeca66005233095e011855f18906d，源码树 c7cb11b7c3b356452053e90af56e801db7ae6fe5，准确 GitHub 父 1d75983d42f8911613eeb433258c24686ae8c9cd。2026-12-23 UTC，Dot Linux x86-64 容器，固定存档构建脚本 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 由现有 Makefile 验证；SeaBIOS 与 OVMF 跑 QEMU TCG。
- IPC_EVENTS 是独立可裁剪的既有有界内核 FIFO 接收就绪桥。只持有真实现存接收授权、且用其自身可信事件身份拥有集合的调用者才能绑定。READABLE 表示当前非空，不含消息、令牌，也不预占或消费数据；等待之后由可信线程自行接收，最后一条出队清除。普通失败不会授予权限；撤销或退役发送方保留旧消息，撤销/退役接收方以及关闭端点或退役其所有者使旧来源终结并清空旧队列。取消/超时均由既有 S3-EVENT 提供，IPC 数据路径仍为非阻塞。
- 宿主 ASan/UBSan 链接生产 Rust/静态 C ABI，验证同一可信调用者的两类身份、READABLE 立即绑定、满、空、权限错误、来源类型隔离（IPC/管道）、终结、订阅回收和 16,384 个 FIFO 操作。两个不合法的裁剪组合的拒绝日志保留。
- 默认和只裁剪 IPC_EVENTS 的干净 all/check/iso/usb 使用相同固定工具。默认 Live PE 1,008,640 B，固定 BIOS 上限 1,031,680 B，余 23,040 B。实际介质内的 ISO/El Torito 和 USB 双引导 PE 都按字节核对，无更改 BIOS 上限或用裁剪代替默认构建。
- 本轮没有用户态 IPC、流程执行、网络、磁盘消息、进程样本或默认挂接；编译时实际核验 EARLY_RUN=0 和 EXT4_RUN_SAMPLE=0。Live 专项使用纯合成字节，默认原版 smoke 的内置可逆临时 VirtIO 盘测试与专项零盘写入分别记录。不声称真机/KVM或完整 S3-IPC/S3-EVENT。

## 复现

从候选干净树运行 tools/build.sh NEW_BUILD 固定工具缓存；另一个 BUILD 追加 IPC_EVENTS=0。用 tools/stock.sh EVIDENCE_DIRECTORY 从候选根按顺序运行默认、裁剪原版；宿主用 tools/host.sh HOST_OUTPUT_DIRECTORY（先创建目录）。tools/verify-media.sh BUILD_DEFAULT BUILD_CUT 核对实际介质载荷。

另从同一精确候选开外置夹具树，运行 python3 tools/apply-fixture.py EVIDENCE/tools/fixture.h。分别创建两个新 BUILD，构建标准 make all iso；裁剪构建加 IPC_EVENTS=0。在独占 QEMU 时依次运行 python3 -B tools/guest.py OUT bios BUILD live、out bios BUILD_CUT cut，然后换 uefi。QMP 串行确认 TCG、从真实 Live ISO 启动、介质零写 flush、原盘哈希和截图逐像素保留。

结果：默认、IPC_EVENTS=0 的双固件原版 smoke 全通过。SeaBIOS/OVMF 各通过正常与裁剪专项，真实 parked worker 在可读后由其自身收第一条，第二条仍保持 READABLE，最后一条清零；已实际触发截止、取消与撤接收权终结唤醒。新的授权与新来源不继承数据或旧票据。专项全程客体零写和零 flush，CLI 正常回归与关机，ISO/合成盘的哈希前后一致。首次实际编译和 QEMU 无非预期失败；只保留明确不合法配置的拒绝日志。默认及裁剪媒体实际发布结构不变。
