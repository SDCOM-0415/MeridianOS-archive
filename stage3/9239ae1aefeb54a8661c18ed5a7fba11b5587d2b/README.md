# 3A-2 / S3-MEM：早期原生 ELF 的独立页表与回收
主仓 `9239ae1aefeb54a8661c18ed5a7fba11b5587d2b` 的集成树为 `5f171ec6eddbb1fdbad5cb5472b0b415ebedbf7d`；下文独立测试源码另列。集成版 clean all/check/ISO/USB、双固件 smoke 和两条 CPL0 QMP 双根专项通过，各验证 22 个私有帧清零。外层 `*-probe-freed.png` 与 JSON 来自本次集成复测。集成侧初次脚本错误使用相对工具路径与旧 BUILD 目录，错误及复跑均在 integrated/；不属内核测试断言。未执行用户程序。

2026-12-23（UTC+08），独立测试提交 `ceea6780277f3c6a18b25fb5492f8c62ecdccab3`，树 `e87fb3c8afcd4c7adddb7c916282d91ceb69b3b9`，父提交 `85b1b1ffe6385c29043e0996f6b5bcd5fcfad9aa`。本包只证明该受测源树；若正式主仓另有合并，以外层主仓 SHA 和集成回归为准。15 个变更文件的哈希与链接、启动调用顺序、裁剪检查见 `review/source.log`。

**范围：正式内核建立、复核并释放一个未激活的样本地址空间。没有执行用户代码。** 只有独立验收夹具从内核态短暂加载两个私有 CR3，访问各自的用户页。CPL0 的读写及页表实测不是 Ring 3 隔离、异常恢复、系统调用、进程切换或完整 S3-MEM 验收。用户 RX 的内核 RAM 别名仍为 supervisor RW、NX，不宣称整机 W^X。未测真机、KVM、SMP、PCID、页错误恢复、安装升级或 USB 启动。

## 结果和边界

- 环境：隔离 x86-64 容器，QEMU 10.0.13、Q35、单核 TCG、256 MiB，SeaBIOS 1024×768、OVMF 1280×800，未挂宿主物理盘、未启用网络。Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GCC 14.2.0。指纹见 `build/clean/tools.log`。采用预取的存档仓 HTTPS Raw 固定提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 缓存，每次由 Makefile 核对逐文件 SHA-256。
- 干净检出：默认与 `EARLY_ELF=0` 各运行 `make all check iso live-usb`、`make smoke`，双固件冷启动、重启、双 VT、PS/2、串口、调度、Virtio 测试盘及预期的独立 #UD 诊断均通过。默认普通/Live PE 分别 353,280 / 772,608 字节，低于现行 1,031,680 字节打包上限。工具、SHA-256、ELF 段表和 smoke 原始记录在 `build/clean/`。开发轮次记录另存于 `build/dev*` 和 `host/dev-01.log`。
- 正式二进制另跑双固件 8 次：默认普通镜像、Live ISO 都显示 `ELF mapped and released; not run`，2 镜像页、4 栈页、5 页表帧。禁 NX 时明确拒绝建映射；裁掉早期镜像后不带解析器、地址空间管理器或相关符号。每次核实内核 CR3 的 PML4[1] 为空，执行 `whoami`、`sched`、`mem`、`shutdown`。见 `guest/*-production.log`、对应 COM1/COM2、QMP、JSON 和 PNG。
- 宿主：真实 Rust 解析器与页表管理代码连接真实 C 物理分配器，替代特权寄存器和单核调度保护。C 先用 ASan+UBSan，再用 UBSan 和 5 GiB 地址区；Rust 对象未插桩，LSan 关闭。每种模式各覆盖 91 个分配失败点（样本 11、最大布局 80），逐个检查回滚和擦除；四个同时存在的根、第五个拒绝、错误所有者、过期代次、错误帧和页表复核、双栈保护页、W+X 段拒绝、R / RX / RW 权限、受限的 A/D 位变化、64 KiB 文件、8 段、64 镜像页和 65 页拒绝。每轮 2,048 次复用，无页数漂移；主测试每模式共回收并逐字节核验 25,880 帧。高地址附加用例验证低页表帧耗尽不借用高页、栈可分配到 5 GiB。见 `host/clean.log`。
- 单独导出同一受测提交，额外编入 `tools/probe.c` 并在样本回收后调用；未替换页表、分配器、调度器或 ELF。每条固件各一次：实际消耗受控空闲页至仅剩 0 至 10 帧，11 次均拒绝并完整回滚。随后创建两个根，交替进行 1,024 次 CPL0 下的页表访问，检查相同 VA 的私有 BSS 和栈值不同。删除 A 后再访问 B；删除 B 后空闲页恢复，128 轮复用均拒绝旧句柄。见 `guest/*-probe-serial.log`。
- 各探针运行发出 73 条 QMP 命令，含 54 次 4 KiB 物理页捕获。分别在 A、B 激活时核验 CR3、CPL=0、CR0.WP、EFER.NXE、共同 supervisor 分支、两段权限、4 页 RW/NX 栈、上下保护页空洞、每帧的 supervisor RAM 别名及页面内容。SeaBIOS A/B 为 `0x122000/0x12d000`，回收后 64,281 空闲页；OVMF 为 `0x12d000/0x138000`，回收后 52,306 空闲页。内核根均回到 `0x100000`。两根的 22 个不同私帧全部逐页捕获核实为零；详细非零表项及内容哈希见 `guest/*-probe-check.json`。不保存原始内存转储。仅为验证正常访问，未执行 ELF 或故意触发用户异常。
- 66 张实际 QMP 帧缓冲截图（开发 smoke 14，干净两种配置 smoke 28，额外正式运行 16，探针 8），从 PPM 无损转成 PNG 并逐像素核对。代表图为 `guest/*-probe-freed.png`、`guest/*-default-boot.png`、`guest/*-no-nx-boot.png`。首轮误按 PNG 文件名收集时无此文件，取现存 PPM 转换成功，记录在 `build/dev-capture.log`。其他拒绝和错误均为预设负例；无未解决的本批断言失败。

## 复现

解包后在证据目录运行 `sha256sum -c CONTENTS.sha256` 与 `python3 -B tools/audit.py`，可离线复核记录及按原始样本、私有写入值重算的页内容 SHA-256。完整复现需项目工具链、Pillow 及匹配的 OVMF 固件，先准备干净受测源码检出、空白输出目录；从源码根目录执行下列命令。可按脚本最后一个可选参数传入已由项目 Makefile 预取的原始工具缓存，否则按项目锁定的 GitHub Raw 下载。不要把证据目录或探针工作目录建在主仓内。

```sh
# E = 解包后的证据目录，OUT = 新的证据目录，PROBE = 尚不存在的临时导出目录
bash "$E/tools/clean.sh" "$OUT"
bash "$E/tools/probe.sh" "$OUT" "$PROBE"
python3 -B "$E/tools/review.py" "$PROBE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" probe --probe-dir "$PROBE"
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" default iso no-nx noearly
done
```

时间、固件保留页、具体物理地址及调试标识可能随环境改变。按权限、页数增减、独立性和控制台行为判定，不把本机地址或整盘哈希当作跨环境常量。
