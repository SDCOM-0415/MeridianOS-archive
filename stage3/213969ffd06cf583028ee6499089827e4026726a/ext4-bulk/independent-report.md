# 3A-3：受限 ext4 只读完整文件，最多 8 KiB

底座为本地 `f8137cebe90316240209726cc1f47c4c9ee55427`、树 `a65869877819fd4de2fb109ede389ff25ae3c6c8`，主代理核对与已推 `5f6549acf779efae39e61ae9cbdf5fadef4c0fb8` 同树。被测源码与树见 `source.txt`。验收日期 2026-12-23 UTC；Linux x86-64 隔离工作树，QEMU Q35 TCG 单核 256 MiB，SeaBIOS VBE / OVMF GOP。使用 Makefile 固定并校验的脚本缓存，e2fsprogs 1.47.2，详见环境及命令日志。不挂载、读取或改写真盘；验证盘均为临时生成的普通文件。

## 功能边界

- EXT4_PROBE v1 追加按表尺寸探测的可信内核 `read_public_bulk`，旧根诊断、1 KiB 单层/嵌套方法和两项根候选数据结构保持不变。旧根候选只请求原双文件表前缀，没有新依赖。未接入生产 Shell、VFS 路由、安装器、用户态 ABI、根卷切换或磁盘 ELF 执行。
- 调用方显式提供 PARTUUID、预期 FS UUID、原有受限 ASCII 路径和 1–8192 字节私有工作区。仍只接受无日志单组既有白名单，保留祖先与文件公开权限、链接计数、完整目录、位图和范围检查；仅单一直接已初始化的连续 extent，最多两个 4 KiB 块，不读取文件空洞、预分配或多个 extent。
- 满足 extent 范围、两个块的分配位及无祖先驻留块重叠后才读取文件数据。最终超级块及平台分区身份复核前，调用方不得观察或发布缓冲区。失败清零有效工作区和报告，成功尾部清零；超出允许的缓冲区边界不接触。调用方可用静态区或页，不建立大型内核栈副本。FS UUID 和 CRC 不是身份认证，也不证明盘上内容为原子快照。
- `xb` 只在测试树中由 `test-only.patch` 插入，使用静态 8 KiB 工作区，逐字节验证合成二进制负载、尾部及守卫；生产镜像符号/字符串检测未包含测试命令。负载不是可执行文件。未做真机、KVM、VMware、并发介质变化、通用 ext4 和磁盘程序执行验收。

## 验收材料和异常记录
正式顺序矩阵 28/28 通过（SeaBIOS 与 OVMF 各 14），30 块临时 HDD、32 张实际画面；每次 QMP 采样到关机前均为零写次数、零写入字节、零 flush，关机后逐盘完整 SHA-256 不变。两固件在同样的 Virtio 配置中，4,097 字节较 4,096 恰多一次 4 KiB 读，8,192 仍仅为两块；8,193 字节或缓冲区过短不读文件数据。8,192 字节正例同时走原生 AHCI。生产不带钩子的普通双固件 cold/reset smoke 独立通过，另有 14 张截图。

| 覆盖 | 证据 |
| --- | --- |
| 生产设备工具、默认及禁用 ext4 构建、产物摘要、测试钩子不存在 | `environment.log`、`final-production-build.log`、`production.sha256`、`final-production-static.log` |
| 双固件原生启动、正常 reset 和测试屏幕 | `stock-smoke/`、`stock-smoke.log`（使用既有写后恢复夹具，不计入只读矩阵） |
| 4,096 / 4,097 / 8,192 / 8,193 字节、精确容量、少一字节、FS UUID 错配/复制、权限、损坏或碎片、守卫与全部 19 个 I/O 位置 | `final-bulk_host.log` |
| 末次 FS 复核换成另一份正常超级块及 I/O 失败均清零；末次 GPT 核对失败不发布、第二块故障、租约/重启、旧 pair 前缀仍可用于根候选 | `final-bulk_host.log`、`final-bulk-service-exact.log` |
| 原根 394 项、原文件 49+5、原嵌套 78+4、双文件真实旧方法和根候选内存语义回归 | `final-host.log`、`final-file_host.log`、`final-tree_host.log`、`final-bulk-service-exact.log`、`legacy-root-host.log` |
| 双固件准确数据、失败输出清零、只读块统计、前后 SHA-256 和实际 PNG | `guest-official/`、`guest-official.log`、`audit-final.log` |
| 独立临时测试镜像 | `prepare-probe.py`、`test-only.patch`、`probe.h`、`final-probe-build.log`、`probe-image.sha256` |

首次生产链接的通用 Rust 迭代组合保留隐式 panic 调用，已换为显式有界分块并重新链接，原失败见 `initial-build.log`。宿主为检验实际旧根候选适配器，首次沿用关闭 RAMFS/VFS 的夹具导致该函数未参与编译；已启用生产同款编译分支重测，原失败见 `bulk-service-vfs-guard-failed.log`。早期比较用 SHA 独立标明 development，不作为最终产物。首轮日志与异常均未替换成成功记录。

## 复现

配置项目既有编译工具、e2fsprogs、Pillow、QEMU/OVMF 和经校验的固定缓存。E 是解包后的 records 目录。

```sh
# 相同干净生产源码根：
make --jobserver-style=pipe -j2 all check iso live-usb
bash "$E/bulk_host.sh"
bash "$E/bulk_service.sh"
bash "$E/trial_host.sh" "$E" host
for test in host service file_host file_service tree_host tree_service; do bash "$E/$test.sh"; done
bash "$E/smoke.sh" "$OUTPUT/stock-smoke" build
# 以下只在单独检出的测试树，勿提交测试钩子：
python3 -B "$E/prepare-probe.py" "$PROBE_WORKTREE"
cd "$PROBE_WORKTREE"
make --jobserver-style=pipe -j2 all iso
python3 -B "$E/guest.py" build "$OUTPUT/guest"
python3 -B "$E/audit.py" "$OUTPUT/guest"
```
