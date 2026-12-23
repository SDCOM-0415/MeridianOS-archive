# Meridian OS 3A-3：内核 VFS 的 RAMFS 原子整文件编辑

- 源码提交 `946a1c67905678d7d1b8babafac5019bc9b38105`；树 `953971578c364709f4870ede54d4927efa152b34`；本地父提交 `bc794363025c1a65b7a22b144c89f51f0a328751` 与主仓 `41e3bbd4ecb7c1b87874d7a51174b4bb54db2001` 等价。
- 2026-12-23 UTC，隔离 Linux 容器，QEMU x86-64 TCG（SeaBIOS / OVMF），工具实际版本见 `environment.log`。工具缓存由 Makefile 固定归档提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 和逐文件摘要校验。
- `write_file_path` 是兼容 v1 表尾的可信内核接口：规范绝对路径、已有父目录、易失 RAMFS，最多 1024 字节的完整创建或完整替换。未开启通用写句柄或权限；已在线 DATA 与锁存 ext4 根拒写，禁止落到同名 RAMFS。既有显式恢复读、既有读取接口和 VFS 默认行为不变。
- 干净检出：默认和 `SHELL_RAMFS=0 EXT4_PROBE=0` 各运行 `make -j2 all check iso`。默认配置分开执行 `make smoke-bios`、`make smoke-uefi`，保存真实 framebuffer。stock smoke 是未插桩产物的既有测试；其既有 Virtio 自检对单独的合成盘做授权往返，不能与下述编辑夹具的全程零盘写混为一谈。
- 外置宿主：真实 Rust RAMFS 与 VFS，45,000 个确定性随机事务、92,242 次快照断言、3,764 次满容量创建拒绝、343 次 8 个文件快照槽全占用时成功替换；覆盖重入拒绝和停启代次。宿主的介质和模块分派使用限域替身，实际介质由下列双固件补验。
- 外置内核夹具：SeaBIOS / OVMF 各运行 Virtio ext4、AHCI ext4（使用 Live ISO）和独立启动的合成 FAT32 DATA 盘；另在无 RAMFS、无 ext4 探针的裁剪配置下，以合成 FAT32 DATA 盘分别启动。合成独立启动用既有布局验证兼容，不运行安装、不宣称生产根切换。验证新建、重复创建、缺失、路径非法、编辑占用、目录不是普通文件、整文件 1024 字节、超限、空数据、容量已满、旧快照内容/元数据、Fat/Ext4 不落同名 RAMFS，以及后端停止、VFS 重启时根仍锁存，显式解绑前不回退。
- 每个夹具仅连接本次新建的合成盘，保留完整盘前后 SHA-256 和 QMP 原始计数；拒写和 RAMFS 更新窗口中主设备读写/flush 次数及字节计数没有变化，整个夹具运行无 guest 写入或 flush，盘前后未变。实际帧为 QEMU screendump；每组使用相同固件顺序依次执行，不混用 vars。
- 初次夹具运行因外置基线 helper 漏拷失败（启动前，`guest-first.log`）；首次产物摘要查错 BIOS 文件名（`products-first-incomplete.log`），裁剪夹具头两次编译有变量未使用警告（`fixture-noram-first.log`、`fixture-noram-second.log`）。均为外置验证准备问题，修正重跑。保留开发和正式构建日志，产品源码无测试夹具或主 Shell/启动/安装器更改。
- 未验证：真机、KVM 实际引导、用户权限、持久编辑、掉电一致性、通用挂载/恢复。没有真实硬盘参与。未使用远程 CI、tag 或 Release。

复验：校验包内 `records/SHA256SUMS`；运行 `python3 audit.py .`。另从源码 SHA 的干净检出使用 `reproduce.sh`；要求配套 QEMU 固件、Pillow 和 e2fsprogs。夹具仅改动独立检出的 `src/kernel/main.c`，差异见 `fixture.patch` 与 `fixture-noram.patch`，不进入主仓。
