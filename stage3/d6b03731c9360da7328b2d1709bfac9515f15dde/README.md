# Meridian OS 3A-4：维护 TTY 按行编辑

- 日期 2026-12-23 UTC；独立的本地源提交 `a5dff1cbc74260125929534f6410992246205769`，树 `8c901c4785d81305ae977ea8b506bc6a8a7e256e`，冻结父提交 `42332001ffdf2c45010b22cba05bf7b27d444b49`。归档归属由集成方按 Git 树与主仓最终提交对照。
- x86-64 持久验证容器；QEMU 10.0.13 Q35/TCG，256 MiB、1 vCPU、无网络；SeaBIOS 1024×768 VBE、OVMF 1280×800 GOP，固件和构建工具哈希在 `build/`。通过现有 Makefile 重新校验固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，未改变固定快照。
- 维护入口：`:n` 按 1-based 编号，`:r N [文本]` 替换，`:i N [文本]` 插到第 N 行之前（行数加 1 为追加），`:d N` 删除第 N 行。草稿操作无磁盘 I/O 写入；`:p`、`:d`、`:clear`、`::`、`:q`、Ctrl+C 与 `:wq` 仍走既有路径。未触及文件权限、保存路径、磁盘设备、Shell 用户态迁移、进程 ABI 或图形编辑。1024 字节含 LF，TTY 每行最多 127 字节输入；没有 UTF-8 文件编辑支持。

## 复现

在等价源码树的全新干净检出中运行。EVIDENCE 是解包目录，PINNED_CACHE 是完整 SHA 对应且预先核对的构建工具目录。确保固定版本 Rust/C 工具链、QEMU、匹配的 OVMF 文件、Python 3.12/Pillow、xorriso、dosfstools 和 mtools 可用。所有 QEMU 顺序启动。

```sh
cd SOURCE
bash EVIDENCE/tools/build.sh EVIDENCE PINNED_CACHE
python3 -B EVIDENCE/tools/glyphs.py > EVIDENCE/host/glyphs.log
bash EVIDENCE/tools/host.sh build EVIDENCE/host > EVIDENCE/host/run.log 2>&1
bash EVIDENCE/tools/run-guests.sh EVIDENCE build
for fw in bios uefi; do
  python3 -B EVIDENCE/tools/guest.py EVIDENCE/guest-interrupt "$fw" build live --quick-cancel
done
cd EVIDENCE
python3 -B tools/audit.py
sha256sum -c CONTENTS.sha256
```

## 验证与界限

- 正常构建用 `make all check iso`，以及原版双启动 `make smoke`，另做静态裁剪 `SHELL_TOOLS=0 SHELL_RAMFS=0 SHELL_FAT32=0 SHELL_LOCALE=0 INSTALLER=0` 的 `all check` 并验证 TTY 基础可用。原版 smoke 有明确的可逆 Virtio 读写及既有 #UD 负例，不属于 Live 零写盘断言。
- 真正 El Torito 光盘启动只在 RAMFS 修改；QMP 和 SHA 核对只读光盘和另附的可写合成数据盘，零写入/flush。FAT32 用单独生成的稀疏 128 MiB 临时合成已安装盘正常启动，挂一个额外独立的测试盘；不使用安装命令、现有镜像、宿主盘或实际硬件。FAT32 仅预期的一次 `:wq` 可写合成目标，之前和之后的草稿编辑/拒绝/取消不增加写计数。退出后逐扇区与空闲的对照镜像比较，确认只改 DATA；以 mtools 独立读取文件，检查导入且原本无末尾 LF 的末行仍无末尾 LF，并核对哨兵文件。私有 OVMF 变量文件不属于 OS 磁盘计数。
- 实际 PS/2 键入编号操作与 Ctrl+C，以及 COM1 输入；两 VT 保存各自草稿，禁止同时编辑同一文件，恢复画面逐像素一致。实际画面从 QMP screendump 无损转换。宿主纯逻辑独立模型执行 32768 次随机操作和固定回归；另用 C 真实 TTY/RAMFS 路径开启 ASan/UBSan（所链接的 Rust 对象未插桩）。未验证 KVM、实体机、拔电原子性、异常 I/O 恢复或 USB。不是整个 3A 验收。
- 首版的独立随机模型准确发现插入时错误地替换目标行；保留该失败日志、首版的源码及 stock 构建/启动日志。最终代码只把插入计划调整为零宽切片，增加宿主明确回归并在干净源码树重建。首轮 BIOS FAT32 另附了 4096 扇区的标准演示盘，系统按既有多本地盘规则降级到 RAMFS。正式 FAT32 探针把一次性额外盘改成不参与自动挂载选择的 4097 扇区，验证它同样没有写入；保留首轮虚拟机的实际画面和日志。另保留独立 C 夹具宏形参同字段名导致的编译失败，以及首轮归档白名单遗漏 Rust 测试扩展名；修复夹具未变动产品源码。宿主与 QEMU 脚本均外置，没有进入产品树。
