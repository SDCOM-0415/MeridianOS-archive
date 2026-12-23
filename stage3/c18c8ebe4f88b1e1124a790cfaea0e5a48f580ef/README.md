# S3-SHM 前置：仅内核匿名字节对象

源 ea77aa857602f5211e58768343f9222b5da9e0f3，树 404d9b40008021f9786fd6133a86b2171dba8bef，父 4f74dbc03ce4c6a65960f6bf3cb572a29f0843d6。工具和测试日期见 build/tools.log。x86-64 执行机，SeaBIOS/OVMF 下 QEMU TCG，无真机、KVM 或远程 CI。

可信 BSP 调用者显式创建、按值读写、回收自己的匿名内存对象。八个槽，至多四页且逻辑大小不自动扩展；经原物理连续段分配、完整清零后才发布代次，没有把非连续容量冒充为连续空间。每次只复制至多 64 字节，异主、越界、旧代清晰拒绝；无值之外的地址、映射、执行、权限或共享授予；只用既有 RAM 内核 NX 恒等别名，缺 NX 不分配。关闭校验并抹清完整段再释放。独立 ANON_OBJECTS=0 可裁剪，无开机对象、文件、用户指针、页表更改或流程。未完成用户共享内存、文件映射、COW 或 IPC 权能转交。

## 复现

1. 精确干净检出，复用经 Make SHA 检查的固定缓存。执行 make -j3 --jobserver-style=pipe all check 和 make smoke。以另一个 BUILD 目录加入 ANON_OBJECTS=0 重跑 all/check/smoke。用 tools/screens.py 保存 QMP 真实像素的无损 PNG。原版 smoke 保留其可逆隔离 Virtio 测试盘写入；下面 Live 专测没有这一写操作。
2. 在该源树 bash tools/host.sh EVIDENCE。链接真实匿名 Rust 和物理内存 C 分配器，在宿主合成 admitted RAM 窗口中跑全满、碎片化、有界复制、旧代次、整 run 擦除和 4096 次释放；只用宿主夹具代替 BSP guard 和 NX 能力查询，未改生产源码。
3. 同源树另一洁净工作树执行 bash tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。只在临时 main 加受信任探针；不运行不相关的早期用户样本，不引入 Shell 或用户 ABI。以 SeaBIOS、OVMF 分别运行 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|cut|no-nx。live 模式原真实物理页跨界读写、页段匿名化、通过旧普通分配器重新领取并检查释放后全部字节为零、八槽满、96 次复用、三段页计数；cut 模式无新 provider；no-nx 使用 QEMU -cpu qemu64,-nx 验证真实拒绝。固件阶段用实际 COM1、PS/2 两 VT 验证邻近操作与 GUI framebuffer。Live ISO 只读、合成 scratch 盘无写入/flush，基线及结束时的 SHA 和 QMP 计数均在各路结果中。
4. 解包后执行 sha256sum -c CONTENTS.sha256 和 python3 -B tools/audit.py。预期拒绝、碎片、裁剪和无 NX 属于产品负例；真实工具或测试失败若出现，附录在 failures/ 并不算通过。
