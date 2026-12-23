# 3A-3：RAMFS 按身份与内容版本防覆盖保存

2026-12-23 UTC，x86-64 容器、QEMU q35/TCG。候选 `1cc216728eabe3d9f09b36a74c42263cf497bdcc`，树 `ae51f63cec3c3dd6126a2b64cace369b1cd4e8b8`；正式父 `87e79a16d2fc5f1ac3114ac4c785d5d9cd9a502c`（树 `05aef732d628c218acce5d778509214dd6c5394f`）。构建工具固定为已核对缓存的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。无推送、tag、Release 或远程 CI；程序、脚本、正式镜像与临时探针各自分开。

## 能力与边界

只增加一个可裁剪 v1 尾 `replace_ramfs_if_current`。可信内核先用已有 `capture_ramfs_versioned` 得到身份与版本；提交时给出非零 pair，接口在同一个原 RAMFS 锁里核对这个普通现存文件、编辑保留及待写长度，然后复用既有整文件发布。最大 1024 字节，0 字节合法，内容不截断；不返回新票，不创建路径。A、B 若先后拿同一票，A 改变数据并成功提交，随后 B 的票便是 STALE。不匹配、删除重建、被另一个对象原子改名覆盖、现已不是普通文件，均拒绝并保留两端内容与版本。活动编辑、无效输入、容量/版本耗尽、DATA 与根路由拒绝按旧边界；失败不发通知。等值的有效保存不推进版本，但仍触发现有文件重读提示，不发父目录新增事件；原无条件写能力没有变化。此为内核易失 RAMFS 的显式防覆盖保存，不是文件锁、页缓存、权限、用户 ABI、磁盘/断电保障、根切换或执行。

## 验证

- `host-first.log`：实际 VFS/RAMFS/event-set 对象，A/B 取同票，B 尝试不同或等值内容都 STALE，获胜文件仍是 A，无第二次通知。覆盖空/满 1024 字节、超长、无效票、忙编辑、各 DATA 路由、删除重建与原子替换、等值与目标版本耗尽。host 夹具只在单独源码副本加入版本注入，真实条件保存实现未被替换；宿主 C 以 ASan/UBSan 编译，Rust 非 sanitizer 插桩。也复跑了旧写入、无替换/替换改名、旧快照和既有通知。
- `stock-build.log`、`cut-build.log`、`renamecut-build.log`：默认干净 `all check iso usb`，`SHELL_RAMFS=0 all check` 和 `RAMFS_RENAME=0 RAMFS_NOTIFY=0 all check`，支持非改名/非通知配置；移除 RAMFS 不提供新入口。正常 Live PE 1,006,592 B，较正式父的同树产品 +2,560 B，原 BIOS 1,031,680 B 下仍余 25,088 B；未抬限。
- `stock-qemu/`：SeaBIOS/OVMF 正式默认官方冷启/reset；官方 smoke 有其固定 Virtio 盘写后复原，把零写证据与之分开。另四组精确原版 Live ISO/USB 两固件验证 QMP 零写/零刷及临时盘、启动介质的整盘摘要不变。
- `guest-qemu/`：两固件各一个独立 Live 真实 VFS A/B 探针，A 提交、B STALE 并保持 A 的字节和通知版本；随后普通 Shell 读回 A。专测均记录实际截图、串口、QMP 零写/零刷与整盘 SHA-256。探针不在产品，未利用已有生产 Shell 入口新增任何命令。
- 首轮外置转换脚本对 Makefile 同行的对象顺序假设错误，保存 `prepare-first.log` 及未完成 patch；纠正后再正式构建。未验证真机/KVM、SMP、进程、磁盘、共享映射、3B；保持 S3-VFS/3A 未完成。

复现：`reproduce.sh <evidence> <clean-source> <new-build-parent> <toolchain-env> <verified-fixed-tool-cache>`。
