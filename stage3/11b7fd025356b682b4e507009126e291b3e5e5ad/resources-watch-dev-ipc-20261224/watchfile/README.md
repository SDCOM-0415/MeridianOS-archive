# 3A-3：维护 Shell 订阅 RAMFS 文件变更

2026-12-24。主仓基线 `11b7fd025356b682b4e507009126e291b3e5e5ad`，独立实测候选 `26ff38bb79fe33af5d7db609b79b6665d5ada07d`，树 `944b22b5af1779bdbc88d7ba8be30e163f425545`。测试对象不等于后续合并提交。

`RAMFS_WATCH_SHELL` 默认关闭，设为 `1` 时启用，依赖 `RAMFS_NOTIFY=1`。当前卷必须是 RAMFS。`watchfile /pair` 订阅本终端的规范绝对文件路径，可先订阅再创建；`watchfile off` 退订并丢弃未读提示。由已接入 VFS 的提交（如 `echo -o`）触发，下次正常命令结束或回车时提示路径，多次变更可合并。不自动读内容，不打断编辑或半行输入，不改持久卷、权限或公开 ABI。单槽基线拒绝第二订阅。未覆盖其他旧 Shell 写入口、用户态通知、真机或并发 SMP，不关闭整个 S3-EVENT/S3-VFS。

- 环境：独立 Debian 13.7 x86-64 云容器，rustc 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03、GCC 14.2，固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。各独立检出执行 `make -j1 VERSION=dev [选项] tools`、`make -j1 VERSION=dev [选项] all check iso usb`。原基线、候选默认、`RAMFS_WATCH_SHELL=1`、裁剪 `RAMFS_NOTIFY=0` 及叠加四槽补丁 `74046fb` 后的 `RAMFS_MULTI_WATCH=1 RAMFS_WATCH_SHELL=1`均通过检查。Live 依次为 1,020,928、1,020,928、1,027,584、1,011,712、1,029,632 B，组合余 2,048 B，未提高 1,031,680 B 上限。默认普通版及 Live 与原基线的可执行节和布局逐字节一致；全文件不相同，仅调试标识及内嵌映像对应的校验值不同。
- 外部夹具：`python3 -B scripts/flags.py` 28 允许、14 预期拒绝；`bash scripts/host.sh 名称 命令 四槽 语言` 分别传入 `0 0 1`、`1 0 1`、`1 0 0`、`1 1 1` 均通过。C 驱动及 Shell/TTY 用 ASan/UBSan，实际 Rust VFS/RAMFS/EventSet 对象未插桩，模块注册表、时钟和后端选择等为宿主替身。三组开启版分别跑 8,192 步双终端模型，覆盖输入 127/128 字节、保留路径、忙槽、编辑、失败写入、确认过期、停止服务和清理。四槽组合只做宿主与构建，不作客体验收。
- UTC 09:13:48–09:18:18，Q35/TCG、单核 256 MiB、无网卡；仅独立开启版 6/6。`make VERSION=dev RAMFS_WATCH_SHELL=1 smoke-bios` 与 `smoke-uefi` 含临时 Virtio 盘写回还原与隔离 #UD。另用外部 `python3 -B scripts/live.py OUT 固件 BUILD enabled 介质` 串行跑 SeaBIOS/OVMF × 只读 ISO/USB，COM1 和 PS/2 驱动真实 Shell，每组 29 项。VT2 创建、追加后 VT1 提示一次，本端提交再提示，退订后不再提示；英简繁切换通过。4 组 Live 启动介质与临时盘均零写零 flush，整盘摘要不变。检查结束后由测试程序终止客体，不代表关机验证。30 张实际 PNG 留本地，`python3 -B scripts/scanout.py <四组目录名>` 对 16 张 Live 图的关键行验字模。为遵守整批 4 张上限，此补充仅存摘录与原始日志、画面 SHA256。
- 失败保留：组合宿主首轮把 VT1 成功写入后留在 VT2 的未读提示误算给随后被拒的写入。修正夹具先在 VT2 验证、读取旧通知，再确认无重复，最后验证拒写；产品不变。首次启动脚本未建记录父目录而失败，尚未拉起 QEMU，建目录后六项均首轮通过。没有单独重跑默认与裁剪客体。
