# Meridian OS 3A-2：早期镜像与静态 ELF 装载计划
主仓 `e39a222dd6491391f2c95e6aa95b0ceb5505f2db` 与独立实测的源码树逐字节一致。外层保留代表性实屏 PNG，完整文本日志和复测脚本见压缩包。

2026-12-23（UTC+08），受测提交 `72e5a8fdcdc3477122704bae7106dd8df2ad7a39`，源码树 `177e535cf1b2482f46f68b60c8e9c2749a5387f2`，基线 `31d0b7574ceeae1ca331552a3fcb9d06f6d4e291`。外层归档按正式主仓提交 SHA；若发布生成另一个提交，用树哈希和 `review/checks.log` 中的 14 项源码哈希核对。完整日志、截图、内存核验、原始早期 ELF 和复现程序在 `evidence.tar.xz`，下文子目录均相对解包目录。

**本次只验证早期文件交接与装载计划。** 112 字节的内部启动记录、固件入口、安装槽和现有分区格式均未改变。没有用户页表、用户映射、BSS 清零或 Ring 3 执行，未选择 syscall ABI；不关闭 3A-1、3A-2、S3-BOOT、S3-MEM 或 S3-USER。单文件已能单独构建，部署仍暂时嵌入 PE，不是外置 initramfs、根卷启动、配套更新或 Linux 兼容性。

## 文件、驻留与暂存（字节）

`make early` 仅用 NASM 生成 `build/early.img`，自写静态 x86-64 ELF64 ET_EXEC。独立目标、干净默认构建、开发构建和升级构建中均为 **4,112** 字节，SHA-256 为 `357759b77e0beb6595390a6c1df0ff0776d889886b91f5bba770580bfa343e90`，存档样本在 `host/early.img`。首段 RX 文件/计划内存 201/201 字节，第二段 RW 16/24 字节，候选入口 `0x00000080000000b0`。样本仅准备将两个常量相加后停留，不假设现成运行时、栈或系统调用。只作静态反汇编，不在宿主或内核调用入口。

| 默认产物 | PE 文件长度 | PE SizeOfImage 与观测驻留长度 | Legacy 512 B 块暂存 | Legacy 光盘 2048 B 块暂存 | 距打包上限 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 普通、安装后 | 347,648 | 3,276,800 | 347,648 | 不适用 | 684,032 |
| Live ISO / USB | 760,832 | 4,739,072 | 760,832 | 761,856 | 270,848 |

- 普通 PE 的安装与升级单槽上限为 1,048,576，余 700,928。固定工具 `bios_image.py` 按 USB 前缀 `(2048−33)×512` 约束两种待打包 PE，实际更严：1,031,680。宿主对两类文件逐一验证恰好该长度可解析、多 1 字节拒绝，另验证 `SizeOfImage` 超过 32 MiB 时拒绝。
- Legacy 的暂存区是 `[0x100000,0x200000)`，分别用到 `0x154e00`、`0x1b9c00`、`0x1ba000`（均不含上界）。Live 光盘还余 286,720。UEFI 不使用该暂存区；两链驻留范围各限 32 MiB。不能把驻留长度当作文件容量。见 `host/default.json`、`host/old.json` 和 `host/upgrade.json`。
- 两类 PE 的独立 `.early` 节均为 `0x40000040`，虚拟长度 4,112，文件对齐后 4,608，不把尾部填充当成 ELF。Live 还含完整普通安装源，故 Live PE 中能找到两份相同 ELF。已逐字节比对 BIOS 普通盘、ISO 的 El Torito 与 ESP 副本，以及 USB 的 BIOS 前缀和 FAT32 ESP 副本。
- 不同路径下开发与正式构建的整个 PE 哈希不相等。逐字节复核：普通 PE 差 7 字节、Live 差 19 字节，仅涉及 CodeView RSDS 调试 GUID 和随普通 PE 改变的安装源校验和，详见 `review/checks.log`。不宣称整个 PE 或 ISO 位级复现。

## 测试与边界

- Linux x86-64 容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GCC 14.2、QEMU 10.0.13；详见 `build/clean/tools.log`。独立干净工作树不带编译产物。仅复用按 GitHub raw 完整 SHA 预取的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 工具输入，各组用原 Makefile 逐文件校验 SHA-256。三组 `all check iso live-usb` 全通过（各 5 个宿主程序、23 个 Python 测试），共 20 个产物哈希已回检。开发态与干净默认构建各执行一次 `make smoke`，每轮双固件冷启动、复位、双 VT、键盘/串口、内存、PIT、PCI、调度、受控 Virtio 读写还原和预期的 #UD 停机均通过。没有远端 CI、标签或发布。
- `repro/host.sh` 将生产 Rust 解析器链接到 C 宿主测试，外加真实 PE 解析代码。C 开启 ASan/UBSan，Rust 未插桩，LSan 关闭。25 个接受和 4,201 个拒绝，包含所有 4,112 种截断长度紧邻不可访问保护页、16 个输入对齐位置、64 KiB/8 段/16 MiB 窗口边界、重叠、W+X、解释器和非法入口。拒绝时检查整张计划全零。另对两类 PE、两种固件布局核对位置、大小、重复节、缺失节和 32 个节标志位逐位翻转；UEFI 高地址重定位仅宿主模拟。详见 `host/tests.log`。
- 正式源码 QEMU Q35 单核、256 MiB、TCG（QMP 确认 KVM 未启用），SeaBIOS VBE 1024×768 与 OVMF GOP 1280×800，关闭网络，不接宿主块设备。每条链 13 次，共 26 次：每链 8 次产生计划、3 次损坏拒绝、2 次裁剪无样本。普通盘、Live ISO、独立 USB、无 NX、安装与升级均分别验证。USB 为固件引导，不宣称内核 xHCI 已就绪。
- 在 22 次含样本的启动中，QMP 读取来宾 `.early` 驻留字节与输入完整比对。两页均为 supervisor、只读，CR0.WP=1；支持 NX 的 20 次另核实 NX 位，禁用 NX 的两次明确降级。26 次在 TTY 查询页表时，候选两页 `0x8000000000` 和 `0x8000001000` 的 PML4 项均为零。文件随内核驻留的物理地址和候选用户虚址是两回事。详见 `qemu/*-memory.json`，`*-boot.png` 是启动时实际帧。
- 每种固件均在独立副本中分别翻转数据字节、构造重算校验和的 W+X 段、改名运输节。依次得到 `rejected checksum`、`rejected ELF profile`、`rejected PE transport`；均无有效计划，到达维护 TTY，`whoami`、`sched` 和正常关机通过。校验和不是认证。PE 地基异常仍需按原策略停止，不能把可选样本降级当作任意损坏都能恢复。
- 各固件用新建 128 MiB QEMU SATA 文件盘验证默认 Live ISO 两次确认后安装，移除光盘独立启动。另以同一源码的测试版本 `v0.0.1 EARLY_ELF=0` 安装，独立启动保存文件及简体中文后，从 `v0.0.2` Live ISO 升级并再次移除光盘。最终确认前验证写入计数为零，核对普通安装 LBA 4131 和升级槽 LBA 8222 的 PE 完整字节。升级前后及冷启动后的 DATA 和语言扇区 SHA-256 一致，读回 `kept-early`。这两个版本仅是本地构建参数，不是发布标签。没有实机、KVM、VMware、SMP、用户进程或新的根卷安装验收。
- 初稿因 NASM 把绝对标签当作 64 位跨节重定位而被 `-Werror` 拒绝，源和日志在 `failures/`，已改为固定候选基址加节内相对偏移；同时确保编译参数在生成架构参数前加入。构建环境无 `llvm-readobj`，节属性采用独立 PE 读取及 `objdump` 交叉核对。非法构建选项 `EARLY_ELF=2` 拒绝是预期对照。开发记录与正式记录分别保留；日志仅脱敏本地路径，PPM 无损转换成 PNG。

## 复现

在受测提交的干净检出内执行。E 为已解包证据目录，OUT 为新的树外输出路径，按项目手册准备匹配的 OVMF_CODE 与 OVMF_VARS、Python 3.12 和 Pillow。离线时可向 build.sh 传第二个参数，为同一完整 SHA 已预取的原始工具目录；省略时由 Makefile 走固定 raw HTTPS。不要在宿主上运行 ELF 样本。

```sh
mkdir -p "$OUT/host" "$OUT/qemu"
bash "$E/repro/build.sh" "$OUT/build"
bash "$E/repro/host.sh" build/default
python3 -B "$E/repro/media.py" "$OUT/host"
python3 -B "$E/repro/review.py"
python3 -B "$E/repro/screens.py" build/default "$OUT/smoke"
python3 -B "$E/repro/guest.py" "$OUT/qemu" bios
python3 -B "$E/repro/guest.py" "$OUT/qemu" uefi
(cd "$E" && sha256sum --quiet -c CONTENTS.sha256 && python3 -B repro/audit.py)
```

