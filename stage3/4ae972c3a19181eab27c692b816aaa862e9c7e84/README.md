# Meridian OS 3A：默认 BIOS Live 第二轮容量优化

- 2026-12-23 UTC，隔离 Linux 容器，固定 QEMU 10.0.13 x86-64 TCG/SeaBIOS/OVMF。精确父 9e57b8426f2b197a07892230b100fc12420e23ec / 树 109f962965e25ec287b4709ebde0e2ea31a8da79。候选 5163f0d8694929bbaf382f75de419b82c7c02fe7 / 树 782da83905a557fd486fbe57590d5bc35983d4eb。GitHub main 核验后才开始组合，未向远端写入。
- 保留现有六个 Shell 前端 C 对象、只将 Clang -Os 改为 -Oz，未改其它编译选项、默认组件、PE 链接、BIOS 上限、引导逻辑或保护。普通 PE 478,208 → 467,968 字节（少 10,240）；Live PE 1,021,440 → 1,000,960（少 20,480），余 30,720 字节 / 30 KiB，原余 10,240 字节。Live .text raw 和 .rdata raw 各少 10,240；后一半来自更小的内嵌普通 PE，与同一构建普通 PE 逐字节一致。不是靠 BSS 或虚拟尺寸计入节省。非 Shell 对象和原 installer/storage 对象机器码/重定位不变；PE 节权限、入口、对外符号和链接格式不变。
- 对照尝试：备份同源码树先比较原 Shell 对象的 -Oz，与 TTY/console/text/surface 额外 -Os。前者余 30 KiB；后者只收回 6,656 字节，没有选。原评估与正式重建都保留链接映射、原始大小和摘要。
- 正式新构建目录及校验过的固定 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 缓存，默认和 INSTALLER=0 各先 all/check 后真实 iso/usb。宿主 pinned Shell 套件另单独用 Clang -Oz 通过。两种构建分别从 ISO 主树、El Torito EFI FAT、USB FAT 和 BIOS ISO/USB 的原始区提取实际 Live PE，均字节一致。
- QEMU 两种固件 stock smoke；默认及裁剪实际 ISO/USB 分别冷启到 TTY（8 次）。重点复验重新编译的 Shell 前端：环境展开、RAMFS 重定向/复制/编辑/通配符、局部 L10N 帮助、双 VT 与 PS/2；仅在本轮新建的 RAMFS 文件做删除测试。原版 smoke 自己的 Virtio 标记盘有原有授权写入还原；本轮 Live 路径不写任何合成媒体。
- QEMU 两种固件各完整走一次空白一次性 SATA 合成文件的只读磁盘菜单、显式两次确认安装、拔 Live 原盘冷启、使用合成下一版本 Live 升级、再拔介质冷启。版本 v80.0.0/v80.0.1 是夹具区别，不是发布；两份均由同一候选构建。菜单不改盘、安装/升级只写合成目标盘，启动 ISO 哈希不变；升级前后 DATA 区和分区表 SHA 一致，KEEP.TXT 持久。未触及真实盘。
- 外置脚本、原始验证记录和真图，主仓不留测试。未声明真机、KVM、更大启动暂存区或 3B。未推送、CI、tag、Release。
