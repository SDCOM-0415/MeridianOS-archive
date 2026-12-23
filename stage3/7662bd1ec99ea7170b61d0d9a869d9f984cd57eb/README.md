# 3A-4 S3-CONFIG：《已安装 DATA 配置只读导入》

- 候选 fa7f22edbbd1fa75bca1643575a884e70b97f39e，源码树 c8ba5b55dac63e11e3e56fe2f70abcf7c5706e44，确切父 ab43c03c0cfaf50a885e3610a578ed14fc62bacf。
- 2026-12-23 UTC，独立 Dot Linux x86-64、QEMU TCG（每个 QMP 核对 query-kvm），SeaBIOS/Q35 Legacy MBR 与 OVMF/Q35 UEFI GPT，固定构建脚本 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 并经 Make 核验。
- 可信控制台服务显式使用版本化 ConfigSnapshot 尾部，只读自动确认且仍在线的唯一安装盘 FAT32 DATA 根的 /MRDCFG.V1，严格专用首行 MERIDIAN_DATA_CONFIG 后接 version/hostname/locale；整体最多 128 字节。先校验数据及旧代次，借用释放后做代次比较并发布。未扩大 FAT32 写权限，不更改现有 lang 历史扇区或应用 locale，不在启动时加载，不支持保存、用户态访问、账户、权限、程序加载或执行。
- 真实专项的写操作仅为具有明确实验意图的 installer 对刚创建的独立 128 MiB SATA 测试盘安装；离线用宿主夹具新建纯资料文件。随后所有读取启动、正常与拒绝、Live 启动及双盘歧义的整个 VM 会话中 QMP 确认目标各零 write/flush，关闭进程后全盘 SHA-256 不变。原版 stock smoke 的内置可逆 VirtIO 示例盘会执行写入并读回恢复原字节，这是既有原版测试，不计作配置写入；不使用任何旧测试盘或真实盘。
- 实测缺记录、同名但无标签的旧普通资料、超限、版本不支持、真盘 cold boot 合法记录、RAMFS 同路径诱饵无 fallback、陈旧代次/ACK、真实 CONFIG 就绪、Live 拒绝和同时出现两块安装盘拒绝。Shell 的 hostname 显示用于证明已经显式提交的真实读回。没有单独在真实 QEMU 操作手工挂载/释放检测（代码要求真实自动来源状态；未验收手工挂载菜单、真机、KVM）。
- clean 默认与独裁剪均通过 all/check/iso/usb 及双固件原版 smoke。普通 PE 474,624 B，默认 Live PE 1,014,784 B，固定 BIOS 载荷 1,031,680 B 之下余 16,896 B。裁剪 Live PE 1,013,760 B。独立验证关闭 RAMFS import 和事件时 DATA 尾部仍能链接。宿主 ASan/UBSan 使用现有真实 Rust 配置和事件模块，已验证 4,164 个坏 DATA 语料、4,096 个既有 RAMFS 坏输入及提交前代次更新、生命周期和零事件失败。
- 首轮外置脚本误传命令行选项使标称裁剪 smoke 和标称独立选项构建实为默认；保留错误记录和实图，但不计认证。重新使用确切参数及新 BUILD 路径验证真实裁剪。主仓不含此目录、fixture 或合成盘；所有镜像仅用于本轮本地验收。

## 复现

1. 从精确候选建干净独立树，用固定版本 Clang/LLD/NASM/Rust、xorriso/mtools/QEMU 及匹配的 OVMF 固件，原树 Makefile 校验固定脚本。
2. 运行 tools/build.sh NEW_BUILD PINNED_ORIGINAL_TOOLS；裁剪重跑并追加 CONFIG_DATA_IMPORT=0。分别运行 make -j1 BUILD=对应输出 smoke，裁剪时必须再次追加 CONFIG_DATA_IMPORT=0。
3. 在另一独立工作树用 tools/apply-fixture.py tools/fixture.h 安装仅测试使用的 hook（见 build/fixture-only.diff）；tools/build.sh 以新目录生成 fixture ISO。从宿主运行 python3 -B tools/guest.py OUT FIXTURE_BUILD bios，退场后运行同命令 uefi。脚本自行创建小型试验盘并清理，不接收已有磁盘；原始 QMP 画面保存像素不变的 PNG。
4. 在候选根用 tools/host.sh EVIDENCE_DIRECTORY 运行 ASan/UBSan。要单验尾部可构建 make CONFIG_DATA_IMPORT=1 CONFIG_IMPORT=0 CONFIG_EVENTS=0 uefi，并核对 kernel.map 与生效 shell-modules.cfg。
