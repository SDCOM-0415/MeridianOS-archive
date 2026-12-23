# 3A-3 FAT32 单簇目录：显式的 Live 只读诊断

2026-12-23 UTC，x86-64 容器，QEMU q35/TCG、SeaBIOS 与 OVMF。源码 `4e00d79c9af21dab7049993a6818ff10858b1fc5`，树 `dc688d43e5b4f8e9586a9685cbc8176bf9b74d88`，正式父 `254c7dd012f08b4268d9d516a669b35cbef89ac4`。构建/测试工具固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，使用已逐文件复核缓存。未推送、未触发远程 CI、未创建 tag 或 Release。

## 范围

新增仅内核可调用接口 `os_storage_fat32_root_diag_v1` 和无 I/O 快照名称复制 `os_fat32_diag_name_v1`，默认不开启；仅 `FAT32_DIR_DIAG=1` 的 Live 内核链接新代码。调用者显式提供唯一 GPT Microsoft Basic Data PARTUUID 和预期的 FAT32 卷序列号，使用新的独立只读扇区桥。目标必须未挂载、非安装或编辑中，没有改老 ext4、DATA、VFS、Shell、程序启动或执行。默认未启用时捕获调用编译为无 I/O 的清零和 UNAVAILABLE；已安装映像即使以配置同时构建也不带诊断提供者。未修改设备协商，不要求底层硬件报告写保护。

只接收校验的 ≤512 MiB FAT32、512 B 扇区/簇、根簇 2、两份镜像 FAT、备份 BPB 一致、单簇根链结束。快照最多 16 个直接子项，只校验相关 FAT 项和子项首簇，不递归、不证明整条子项文件链、不读取文件内容。失败清零，双端 GPT 与指定 BPB、根目录最后复核，并不意味着介质内容原子不变。版本化存储分别保留物理槽、原短项、类型、展示 UTF-8 与回退标识。还可取 ASCII-only 的终端安全表示，把非 ASCII、控制/方向字节转义为 `\xHH`，小缓冲拒绝，无部分结果。这不是通用只读 FAT 挂载、根切换、长文件名查找或写入。真机、VMware、KVM 及多扇区目录未验；不勾完成项。

## 主机与来宾

- `host-final.log`：独立 `mkfs.fat` + mtools 的 64 MiB 真实目录，`fsck.fat -n` 验证。5 个普通文件/目录保留中英文、大小写、短项身份和边界；验证方向控制字节转义、坏长项回退、16 行上限、短缓冲清零、错序列、镜像 FAT、备份缺口、根链与首簇、17 个逐次 I/O 失败和最后一次比较变化。另验证默认关闭的入口干净拒绝。初次发现转义迭代多前进一字节，`host-first.log` 保留，校正后全通过。
- `final-guest-{bios,uefi}/`：每固件 5 个真实来宾试验，包括 native Virtio、AHCI 正例/错序列、坏 LFN 回退、坏 FAT 镜像无发布及拒绝 Linux GPT 类型。由一份不进源码的只在 Live 测试映像激活的短探针明确调用正式 API。每个临时盘前后完整 SHA-256 一致，QMP 无写入/刷盘。
- `final-stock/`：完全未加探针的默认产品，官方两固件冷启动/重启及 SeaBIOS/OVMF × ISO/USB 各 10 项 RAMFS/TTY 回归。官方 smoke 有既定 Virtio 测试盘写后复原，不能称零写；四个默认 Live 用例单独证实零写/刷盘。
- `final-enabled/`：完全未加探针的 opt-in Live 镜像经 SeaBIOS/OVMF × ISO/USB 四组原版 RAMFS/TTY 回归，各 10 项，零写/刷盘，启动介质与临时盘完整哈希不变。这些原版画面是回归证据，功能验证仅见前述实际显式 API 专测。
- `final-{default,enabled,cut}.log`：清洁树默认与 opt-in `all check iso usb`、`SHELL_FAT32=0 all check` 通过。试图配合 FAT32 裁剪开启诊断明确拒绝。脚本 `reproduce.sh <evidence> <clean-source> <new-build-parent> <toolchain-env> <verified-fixed-tool-cache>`。不附源码树内测试、镜像、缓存或调试产物。

## 容量与保留失败

`size-audit.log` 保留实际 PE raw/virtual section、linker map 符号、SHA-256。旧 Live 1,012,736 B；初候选默认开启为 1,029,632 B，净增 16,896 B（.text 实长 +8,672，.rdata +8,048，后者含嵌入的安装 PE 增长 7,680）；探针初版达 1,032,192 B，超过不变的原 BIOS 限制 1,031,680 B，保留构建日志。最终 Live 默认 1,012,736 B（余 18,944），启用 1,021,952 B（余 9,728），两者安装 PE 473,600 B 且均不含功能；探针 1,026,560 B。默认和启用配置都不裁任何之前组件，不调整容量。前一次微型探针只构建 ISO，缺通用 QEMU 驱动要求的测试盘文件，专测启动前即拒绝；旧候选输出保留，精确新树以 all + iso 重建后执行，不用旧候选结果代替新证据。
