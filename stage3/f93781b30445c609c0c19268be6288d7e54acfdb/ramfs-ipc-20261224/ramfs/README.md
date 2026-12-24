# 3A-3：RAMFS 精确路径独立订阅

2026-12-24，主仓基线 `f93781b30445c609c0c19268be6288d7e54acfdb`；实测候选 `74046fb771acc8eb3e4ff49cd61a954ddb9a0a8a`，树 `b54d649ff94f84796fa8ea5b977108f2bebd8e27`。仅这次增量，不能关闭 S3-VFS 或 S3-EVENT。默认仍为一槽；`RAMFS_MULTI_WATCH=1` 可在原 VFS v1 上共用四个文件/目录订阅，各自确认、独立关闭。不扩大权限或写盘范围，不等于用户态通知或所有写者的监听。

- 环境：独立 Debian 13.7 x86-64 云容器，rustc 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03；固定存档工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。构建命令 `make -j2 VERSION=dev [选项] tools`、`make -j2 VERSION=dev [选项] all check iso usb`。干净默认、四槽、`RAMFS_NOTIFY=0` 均通过；Live 分别 1,020,928、1,022,976、1,011,712 B，均低于 1,031,680 B。首版默认比基线多 512 B，复用发布逻辑后恢复。裁剪版仅构建检查。
- 外部夹具 `python3 -B scripts/flags.py`：22 组允许、14 组预期拒绝；`bash scripts/host.sh 名称 四槽 条件删除 版本上限夹具` 四轮 000、100、110、111 通过。C 驱动启用 ASan/UBSan，Rust VFS、RAMFS、EventSet、timer 对象未插桩，模拟单线程调度。四槽轮各 32,768 步独立模型；覆盖满槽、错误所有者、移除后重复、跨目录改名、陈旧确认与发布失败。111 仅在临时副本注入版本耗尽。
- UTC 08:42:33–08:52:44，Q35/TCG、单核 256 MiB，无网卡，SeaBIOS/OVMF。预定矩阵 14/14：默认和四槽各跑 `make VERSION=dev [选项] smoke-bios`、`smoke-uefi`，原版仅用临时 Virtio 盘写回还原并跑隔离 #UD；另通过 `python3 -B scripts/live.py OUT 固件 BUILD 配置 介质` 验证两配置 × 两固件 × 只读 ISO/USB，外加独立探针 ISO 两固件。10 组 Live 启动介质和临时测试盘 QMP 零写零 flush，前后整盘摘要不变。退出后复核 QEMU=0。
- 探针只给独立副本增加 Shell 调用入口，三个相关 Rust 对象与四槽版逐字节相同。真实两个 worker 分集阻塞，普通 `echo -o` 创建唤醒并 join；追加只通知文件，迟到确认失败，同父改名命中四来源，内容正确，移除重绑不复用。生产 Shell 不含探针。
- **额外首帧严格断言失败**：`python3 -B scripts/check-frame-text-strict.py records src/src/kernel/text.c 42` 在四槽 BIOS ISO 第一帧读到欢迎词与提示符下仍有 14 行启动日志，原图保留。复核 `check-frame-text.py` 在全部 42 张 Live 实屏抽读字模，首五行、操作后画面和 VT 回显均符合，后续写入图无残留。不能声称首帧原子刷新或真机通过。该批 RAMFS 每种固件只留一张关键 PNG；原始文本摘要和关键摘录分别见同目录两份文本。
