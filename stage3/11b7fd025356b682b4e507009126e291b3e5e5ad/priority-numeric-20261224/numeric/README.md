# 3A · S3-TIME-4：按维护 VT 选择 KiB 数字分组

2026-12-24 UTC，本地 Linux x86-64 容器，非远程 CI。独立候选，供集成复核：
- 代码 f80fce76bc049bf9c5f42c0ef4c360dfb0264a0f，树 083b25cf447c19ecd4ee54b72c7f9d948adf161a
- 父 a3d0dd7c856c8f57210a998b62feb6f51c2e4274，变更补丁 SHA256 c8fb4815e9bc7f0a6cb5b8ac81ffbdc40b2c3588bc71c673b7207944d25d36f9
- 存档工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da（固定缓存，原校验）。Clang/LLD 19.1.7、rustc 1.85.1、GCC 14.2.0、GNU Make 4.4.1。

仅在既有 TIME_ZONES=1 下，显式 `free local` 按当前 VT 的易失 `NUMBER_GROUP` 读取 comma、dot 或 none。未设置不分组；空值、大小写不符或不支持的值先提示，再完整输出原始数字。普通 `free` 不受影响。未新增构建开关、公共 ABI、时钟写入或持久化；不是系统全局区域设置，也不关闭整项 S3-TIME-4。

## 构建和失败复核

父、候选分别从独立干净检出进行以下构建。两者原有五个宿主二进制和 23 项测试均通过；这些原有测试不替代下文的启用态交互检查。

```
nice -n19 make -j1 --no-print-directory VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 TIME_ZONES=1 tools
nice -n19 make -j1 --no-print-directory VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 TIME_ZONES=1 all check iso usb
```

Live PE 1,025,536 → 1,026,048 B，增加 512 B，距 BIOS 原上限 1,031,680 B 尚余 5,632 B。安装 PE 均为 480,256 B，内容不同。具体摘要见 artifacts-SHA256.tsv。不推断其他开关组合。

首次查找独立旧提交未命中集成历史，已直接逐字节确认仓库规则与已核对版本一致。初稿默认对象对照失败：除 COFF 时间戳外，抽取函数使三处 KiB 字面量换位，虽反汇编相同仍调整回原分支。保留初次结果摘要。最终补丁与复核输入一致，双方均以默认开关执行：

```
make -j1 --no-print-directory VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 build/obj/src/kernel/{shell.c,locale.c,shell_tools.c}.obj
llvm-objdump -dr <object>
llvm-objcopy --strip-debug <object> <stripped>
```

三个对象反汇编一致；去调试后只排除已定位的 COFF TimeDateStamp（偏移 4..7），其余字节含代码、字面量、符号、重定位均相同。未宣称原始对象、PDB 或完整默认镜像相同；本轮未重跑默认客机或标准 smoke。

## 独立宿主和 Live 验证

临时夹具命令 `nice -n19 bash tools/host.sh num1 src model`。复用固定 tests/shell.c 替身及真实 Shell、TTY、语言目录、Rust 主机对象；模拟页计数，不代表实机内存。C 使用 GCC C17 -O1 -Wall -Wextra -Werror -fsanitize=address,undefined -fno-sanitize-recover=all，Rust 未插桩，LSan 关闭。测试源 SHA256 4b682a2b0b092a3edcb6e8075708f9198276c15c4f58c4ed31f4177836dcac25。

TIME_ZONES/SHELL_LOCALE 1/1、1/0、0/1 分别通过 32,844、32,840、3 次输出检查（共 65,687，含 151 次交互）。覆盖两组各 8,192 对随机计数的四种显示、0 至 18,446,744,073,709,551,612 KiB 边界、非法值回退、删除和覆盖、环境表满、超长值拒绝、两 VT、帮助及多余参数。每次各读一次总页数与可用页数。

临时封装在同一把独占锁内串行调用固定 qemu.py 驱动。总入口：

```
MERIDIAN_VM_WINDOW=approved CHECK_CANDIDATE=num1 bash tools/window.sh window1 enabled-bios-iso-1 enabled-uefi-iso-1 enabled-bios-usb-1 enabled-uefi-usb-1
```

SeaBIOS、OVMF × 只读 ISO、USB，Q35/TCG、单核、256 MiB、独立 Virtio 临时盘。四条首次全部通过，共 122 项检查、64 次内存输出，10 次无效偏好按预期提示并回退。COM1 与 PS/2 验证：VT1 `env NUMBER_GROUP=comma`、`free local`、`free`；切 VT2 初始无分组、设 dot，返回 VT1 仍为 comma。再测错误值、none、`env -u NUMBER_GROUP`、多余参数、恢复。每次总量等于已用加可用。ISO 另测简繁英提示与原有 Asia/Shanghai、dmy、12h 时间格式并存。两块介质 QMP 读字节、写字节、写操作和 flush 计数从启动完成到结束保持不变，写入和 flush 为零，前后摘要相同。11:22:08 UTC 进程归零、锁释放并复取确认。

每条捕获两张 QMP 实际画面，核对尺寸、显示内容和无损转换像素；另目视抽检 BIOS ISO VT1 恢复、UEFI ISO VT2 点分组。仅附文本摘要，不含图片、镜像、构建产物、完整日志或临时测试工具。routes.tsv 为逐路结果，screens.tsv 为本地画面摘要，key.tsv 为关键摘录，raw-log-sha256.tsv 是 44 项原始日志和记录摘要。本轮不含安装持久化、实机或面向应用的区域运行库。
