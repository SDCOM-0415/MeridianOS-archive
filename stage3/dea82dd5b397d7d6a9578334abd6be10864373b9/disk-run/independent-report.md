# 3A-2 / 3A-3：仅执行与本次内置 ELF 完全一致的磁盘样本副本

2026-12-23。受测提交 `b3cb07517330401a843790308197c41d679ae83a`，树 `c7e223c7ae676d07173aa5189187089ff7036add`，父 `244623f17fcc396ac5cc581838fdf26da994e6bd`。主线若另行整合，以外层主仓标识和集成结果为准。未推送、未打标签、未发版、未触发远程 CI。

仅 `EXT4_RUN_SAMPLE=1 EARLY_RUN=1 EARLY_ELF=1 EXT4_PROBE=1` 编译路径，不在产品启动、Shell、trap 或系统调用上接线。外置夹具通过内核控制台服务线程显式调用一次诊断。先以 GPT PARTUUID、FS UUID 和规范公开绝对路径完整只读取得文件。释放提供者引用、核对身份及长度并逐字节证明一致后，再确认服务上下文；从同一个内核独占工作区映射，而不是读第二次或改用内置指针。进入既有 runner 前擦除缓冲，返回后擦除并释放缓冲、用户地址空间和临时特权栈。只返回无指针统计、退出状态或拒绝理由。开机已有内置 ELF、IPC、RAMFS TTY 和映射核验路径均保留。没有任意外置 ELF 执行、公开 ABI、文件系统权限扩展、生产启动根卷切换或签名验证。

## 验证

- `build/{run,default}.log`：干净实际 x86-64 `make all check iso`、目标与 ELF SHA-256；两组在 SeaBIOS 与 OVMF 下运行原 pinned `make smoke`。默认对象无执行入口，启用对象虽含入口但 main/Shell 不调用；禁 ext4 或禁早期 ELF 的实际对象均不链接该 HAL 或 scratch 符号，错误开关组合在 Makefile 拒绝。原 smoke 最后一次独立 CPL0 #UD panic 属预期。
- `guest/`：仅夹具在 Q35 单核 TCG 下从 Live ISO 启动，Virtio 精确副本、AHCI 只改末字节、Virtio 精确故障样本及相同文件但私有父目录共八次，覆盖 SeaBIOS 与 OVMF。两固件的正常样本在执行命令时出现真实 CPL3 `int 0x81`，回到内核退出 42；故障样本在夹具同时重建当次内置与盘上 ELF，使同一字节串在 Ring 3 执行 #UD（向量 6），仍回 TTY 并正常回收。末字节不同虽然长度和 ELF 结构未改，仍被拒绝且没有新增 CPL3 事件；文件完全一致但父目录缺少其他用户的遍历位，也拒绝且不进入 Ring 3。显式错 PARTUUID、错 FS UUID、非规范路径、缺启动引用、4 个空间占满和第二次尝试均无 CPL3。内置两个样本与内核 IPC 的日志独立保留；故障构建中改变内置 ELF 的仅是夹具，故两个内置样本也记录 #UD。
- 每个操作后核对 CR3 和空闲页数，关机前再从 QMP 确认回到 CPL0/内核根，实际交互 `sched` 和关机。各合成盘的 QMP 块统计在开机、操作前后和关机前均 **0 写操作/0 写字节/0 flush**；临时盘关机后 SHA-256 不变。没有宿主磁盘或网络，截图取真实 QMP 帧缓冲。
- `host/run.log`：14 条策略在正常退出、用户异常、HAL 拒绝三组执行。真实 C 诊断/路径/ELF 解析，模块、地址空间和 HAL 使用可观测替身。实际检查映射收到的是磁盘工作区而非内置 PE 指针，进入 HAL 前 8192 字节已清零，回收前再次清零；拒绝案例未执行且资源归还。测试错身份、差长度、末字节不同、读不完整、模块释放失败、空间与 scratch 不足、重试后拒绝第二次执行。C ASan/UBSan，Rust 未插桩、关闭 LSan。老映射和裁剪宿主套件原样复跑。
- 测试钩只在临时导出（`fixtures/*.patch`）。首次缺少 e2fsprogs 路径，未进入 QEMU；见 `fixtures/first-missing-mke2fs.log`。环境和固件见 `build/tools.log`。未测 KVM、真机、USB 启动或超出受控 ext4 配置的任意盘。

## 复现

解包执行 `sha256sum -c CONTENTS.sha256`、`python3 -B tools/audit.py`。从同一 SHA 的干净检出运行：

```sh
bash "$E/tools/clean.sh" "$OUT" "$CACHE"
bash "$E/tools/build-fixture.sh" "$OUT" "$FIX-exact" exact
bash "$E/tools/build-fixture.sh" "$OUT" "$FIX-fault" fault
python3 -B "$E/tools/guest.py" "$FIX-exact/build/run" "$OUT/guest/exact" exact
python3 -B "$E/tools/guest.py" "$FIX-exact/build/run" "$OUT/guest/changed" changed
python3 -B "$E/tools/guest.py" "$FIX-fault/build/run" "$OUT/guest/fault" fault
python3 -B "$E/tools/guest.py" "$FIX-exact/build/run" "$OUT/guest/private" private
```

E 为解包目录，OUT 和 FIX 为主仓外的输出目录和临时前缀，CACHE 可省略，设置时必须为 Makefile 固定 raw 工具快照（仍逐项校验）。需要 QEMU/OVMF、Pillow、e2fsprogs、项目工具链。建议顺序执行 OVMF。
