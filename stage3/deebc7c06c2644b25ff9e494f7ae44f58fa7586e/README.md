# Meridian OS 3A-3：BIOS Live 容量修复后复验原生块设备只读快照

- 2026-12-23 UTC，隔离 Linux，QEMU x86-64 TCG / SeaBIOS 与 OVMF。新提交 7062904d34e61d406279699831487cfd2dff89ef，树 fc745a834e2471c7ba9b476ad603ee099090c48f。精确 GitHub 父 0a26c64c8bd2d76ee80fdd282c1ab98743d024f9，树 ecf3c201e32654ebab7b5a461a645a5f8e392411。旧补丁 1d9884de0ca3c1132339ac9b9cdb03af2768269d 的稳定 patch-id 与重放产物完全相同。只有原几何补丁的九个文件发生变化，保留 D-027 与 BIOS 容量修复。上游精确对象在 GitHub main 已确认后方拉取，未向任何远端修改。
- 默认全新 BUILD，固定校验 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 工具：先 make all check，再 make iso usb。新的 Live PE 1,012,736 字节，低于现有 BIOS 上限 1,031,680，余 18,944 字节；容量修复后的父树为 1,009,664 字节，增加 3,072 字节。ISO 主树、El Torito EFI FAT、USB FAT、BIOS CD、BIOS USB 五处实际载荷逐字节一致，正式构建镜像摘要和工具版本在 products.log/toolchain.log。
- 未插桩正式产物：两固件 stock smoke；两固件实际默认 ISO 与 USB 各独立冷启至 TTY，检查 COM1 与 PS/2、VT 切换和 RAMFS 操作。每次正式 Live 冷启使用只读启动设备、独立合成观察盘；其前后摘要相同，盘写/flush 为零。原版开发 smoke 的既有 Virtio 自检对另一枚标记合成盘写入并还原，不能当作几何零写轮次。
- 实际几何夹具：同一候选检出，默认配置构建真实 ISO，只外置注入验证程序。两固件各验混合 Virtio/AHCI、只读与现代 Virtio、清单超额、无盘，QMP/QOM 核对实际 PCI、容量、块大小、型号与只读标志。查询窗口不发设备命令，无读/写/flush 计数变化；整轮合成媒体摘要前后相同。ATA 512e 报 512/4096；QOM 512n 设置与 QEMU ATA 数据矛盾，不把物理大小填作 512。Virtio 未协商介质几何字段，仍未知。宿主 UBSan 65,536 个 ATA word 106 编码 + 溢出/裁剪/忙/空/未支持通过。
- 旧轮阻塞与失败原始日志在 old-first-failures；完整旧轮（含失败截图、QMP 与构建）另有保全包 SHA-256 257a136dd424021e5fa43eb4d8b4e425a392947ef9d5f8211b3c91c7d31cf22d，其次级文档给出 OASIS Virtio 1.2 / ATA8-ACS 约束。QEMU 未成功实例化真正 4Kn SATA，未声称逻辑 4K I/O、热插拔、NVMe、真机、KVM 或系统根卷。无需本轮重复上游已验的安装/升级；没有采用正式启动介质的写测试。
- 归档纯证据无整盘镜像、缓存或私有路径。独立 BIOS/UEFI 小包可分别核对，完整包取出 records 后校验 SHA256SUMS 并运行 python3 audit.py .。只本地提交，不推送、CI、tag 或 Release。

本轮的外置执行顺序脚本曾因在运行时改成可搬运路径而尾段解析中断（replay-sequence-interruption.log）；已完成的默认/Live 运行没有失败，尚未启动的几何矩阵改由独立命令执行。包内为修正后的非交互式复验脚本。
