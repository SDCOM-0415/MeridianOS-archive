# 3A-2 / 3A-3：显式磁盘文件的内置样本映射核验

受测提交 `244623f17fcc396ac5cc581838fdf26da994e6bd`，树 `05fa741160b7ccc26ada0e94e903ab254f7e553c`，父 `b09efd1f09008d13d2822198e24f4fc96fe1a41d`。2026-12-23（UTC+08）在 x86-64 容器验证，未推送、不发版、不触发远端 CI。正式归档按主仓最终 SHA。

此入口是**内核私有诊断**。由受信内核控制台服务线程提交明确 GPT PARTUUID、FS UUID 和规范路径，通过既有只读 ext4 完整读取、核对分区和 FS 身份，再比较磁盘文件和当前启动已复核的 PE 只读样本长度及每个字节。完全一致才从不可变的内置节建立独立的未激活映射，查询并回收后仅返回统计。不会切换 CR3、执行磁盘字节、返回映射或数据、挂载根卷、接入生产 Shell/开机、增加 syscall 或用户 IPC。校验和不认证内置镜像来源。禁用 EARLY_ELF 或 EXT4_PROBE 时不可用。

- 干净默认 `make all check iso live-usb` 和 SeaBIOS、OVMF 双链 smoke 通过。ISO、USB 自身只构建，独立测试夹具用 Live ISO 启动，不验收生产 ISO 安装或 USB 启动。保留基线 smoke 的预期独立 #UD 诊断。正式二进制不含测试 Shell 命令、入口挂钩或 Ring 3 执行路径。
- 既有宿主规划断言保持通过，C 适配器用 ASan/UBSan 测试：10 项新映射策略包括严格等长、末字节不同、完整读失败、释放提供者失败、上下文错误、内置样本不可用、缺少启动来源、分配失败及重试；缺任一提供者的 3 组合也通过裁剪宿主测试。另各编译一次禁用配置的实际 x86-64 目标对象，符号审计确认无运行期提供者引用。实际 ELF 校验器和 ext4 路径校验器链接到测试，磁盘提供者和映射回调用观测替身，Rust 未插桩；真实存储和页表在来宾另验。
- SeaBIOS/VBE 1024×768 与 OVMF/GOP 1280×800，Q35 单核 TCG，256 MiB，不联网、不挂载宿主设备。正式源码的独立 fixture 加两个一次性测试插入点（`build/fixture.patch`），不进产品提交。每固件从 Live ISO 各运行两次：Virtio 合成盘装当前内置精确样本；AHCI 合成盘只修改样本末字节。两者 ELF 结构仍合法且长度 4112、2 段/2 镜像页，**只有逐字节一致者允许建立并回收独立映射**。
- 每固件精确样本另核对错误 PARTUUID、错误 FS UUID、非法路径、缺少内置样本来源、四个地址空间占满后的明确拒绝及释放后重试。每个诊断检查 CR3、空闲页、工作区两端哨兵；全部 8 KiB 工作缓冲遍历确认清零。容量拒绝不破坏其他四个映射。QMP 断言零写操作、写字节、flush，以及所有临时盘关闭后 SHA-256 与启动前一致。来宾日志只保留只读映射回收，不见磁盘执行和用户切换；TTY 保持 RAMFS。
- 22 张原始 QMP 帧缓冲截图，代表每固件 `exact-decision` 与 `changed-decision`，以及错误 UUID、地址空间占满。全量串口、QMP、统计、失败与 SHA 见 `guest/`、`host/` 和 `build/`。首轮未带生成夹具的一个 Python 依赖，运行在启动 QEMU 前停止；恢复夹具依赖后重跑，记录见 `build/guest-first-missing-fixture.log`。未测 KVM、真机、更广 ext4 特性、第三方应用、挂载、签名或部署策略。

复现：从受测提交的干净检出运行 `bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"`，E 为证据路径，OUT 为新证据目录，PROBE 为相同提交的独立干净工作树，CACHE 为 Makefile 固定原始工具缓存。然后运行 `bash "$E/tools/run-guest.sh" "$OUT" "$PROBE"`，需支持项目 fixture 参数的 e2fsprogs、QEMU 固件和 Pillow；按需设置 `E2FSPROGS_PATH` 或直接设置工具 PATH/库路径。宿主检查执行 `ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 bash "$E/tools/host.sh"`。解包可用 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py` 离线复核。
