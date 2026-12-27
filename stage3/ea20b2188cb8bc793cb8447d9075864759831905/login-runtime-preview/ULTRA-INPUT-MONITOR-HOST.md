# 部署受保护输入：活动期隔离与取名交接（仅宿主）

2026-12-27 UTC，Linux x86-64 隔离容器，rustc 1.85.1、GCC 14.2.0、Clang 19.1.7。无实际设备或介质访问、无部署批准及账号文件、无虚拟机和截图。以下为未提交的候选树，不是主仓提交或阶段验收。有条件合入时另记录对应主仓完整提交及来宾证据。

- 输入树 `2e96413774ce4e7b9107994c538fce1827d77b6a`，输出树 `547f641408ecae16279c897c83054b87df07edac`，完整补丁 SHA-256 `d160e56b2c881eb7da6c56ea030bc2a69f6eb088af5420c4cd0ee076318eec23`。独立索引 `git read-tree` → `git apply --cached --check` → `git apply --cached` → `git diff --cached --check` → `git write-tree` 通过。
- `INSTALLED_INPUT_TRACE=1` 默认关，要求 `INSTALLED_LOGIN=1 INSTALLED_PS2=1`。QA 仅在 READY 且受保护轮询返回后从永久控制台发布两条固定消息，各最多一次；在原有非阻塞设备和调度保护内只操作一个原子状态字节。保护屏已从诊断日志单向移交。不打印阶段数、输入、身份、长度、时间、策略或核验结果；首次完整表单在取名前清理则不能由之后的尝试补发第二条。停机后报告独立，未改动。
- 宿主断言的活动期输出字面量（不是来宾日志）：

```text
QA: input isolated
QA: broker capture
```

第一条在编辑器成功进入隔离后，第二条在同一表单完成取名、交给代理时，早于名称与策略比对。第二条**不说明**秘密已提交，也不说明登录、会话或 Shell 结果。日志输出有开销，不保证与非诊断镜像时序相同。

## 目标对象和开关

部署选项：`PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 TRUST_RDSEED=1 INSTALLED_LOGIN=1 INSTALLED_PS2=1`。只用合成板型/摘要；未使用独立授权，未制作已封签或可登录镜像。直接构建两个目标首次因本环境缺 `x86_64-unknown-none` 的 Rust core，构建用户 ELF 前置项失败（E0463）；改用实际 C 目标和按 dry-run 参数编译独立 Rust UEFI 对象，五角色环境摘要为由 01 至 05 各自重复 32 次生成的合成值。未将该结果计作用户 ELF、整机链接或启动。

```sh
make VERSION=dev $profile $options build/installed-root/boot/main.obj
make -n VERSION=dev $profile $options build/installed-root/boot/protected-console.obj
rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort \
  -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp ${trace_cfg} \
  --target x86_64-unknown-uefi -C no-redzone=yes -C opt-level=s \
  src/kernel/protected_console.rs -o build/installed-root/boot/protected-console.obj
```

`INSTALLED_LOGIN_TRACE` 与 `INSTALLED_INPUT_TRACE` 的开关分别对应 `--cfg os_installed_login_trace` 与 `--cfg os_installed_input_trace`，各自只在打开时传入。新开关设非法值、缺登录档、缺专用 PS/2 三例均被 Make 拒绝。按 `size`，新观察开关单开时入口及控制台 text 合计 +249 B，bss +5 B；与原停机诊断同开相对只开停机诊断为 +260 B、+5 B。

- 关闭新观察、旧诊断关/开时，两树 Rust 对象分别逐字节一致，SHA-256 `d05e1e54aca2281f46843140849f076eeb65195b260043a21a4121f7e0c3d536` / `c3a73be2d52c46207069b2a13c8632aa60688189858b6670885ae3b4ed276c63`。
- 两树 C 对象整体不同；`objdump -dr build/installed-root/boot/main.obj` 分别逐字一致，SHA-256 `7d017a916c5401f0e7f07be65690db9023632fdbb5d2b0e27bc5c76a5cda22c0` / `5695cc62eda4028b5ef3e370b6d0e789c746f73dbc1ad55f901b74852d6e6543`；.text、.data、.rdata 转储一致。
- 入口构建日志 SHA-256（两树关/只开停机、新树只开采集/两者开）：`be1d8ea50c7965fff0bbcc86b3ab5fbe5b0ca0d07eb73f2021939dfc1ed09f59`、`40ce02425a70ad11b7e86b5efbe405e635261c5611e5c03db1adf13c3f5f22bc`、`0e912594dc742e67aaa174d1f8b01074dcdc68cdd65e49794610e7e52a005c9b`、`d7b2d9f9dedd64732490ce95af9f87005f288f85f113fc5916eda7334ad9688f`。

## 宿主差分

命令：`bash host.sh <源码目录> <输出目录> <新观察0/1> <停机诊断0/1> <gcc或clang>`。临时宿主驱动编译真实 `src/boot/installed/main.c` 的 `start_init()`、`src/kernel/protected_console.rs` 及 `src/kernel/tty_input.rs`；模拟设备、调度器、受信代理、挂载与监督来源，仅内存内生成输入。Rust -Os，C 分别 GCC -O2 -fsanitize=undefined -fno-sanitize-recover=all 与 Clang -Oz。开启原停机诊断时仅在宿主把该观察者的存储端与受保护终端一起编译，不模拟完整进程账本。

20 场景 × 原版/改后关/改后开 × 原停机诊断 0/1 × 两套 C 编译器 = **240/240 通过**。含正常交接、空轮询、无 READY、空行、过短、半途撤销、隔离失败、设备丢失、隔离未取、陈旧请求清理再尝试、同轮交接、重复尝试、取后接收方拒绝与清理。每例独立进程，在停机前断言固定消息及顺序、非 READY 和保护内不得输出、重复轮询不重报；取后接收和拒绝不改变活动期两条消息。12 份宿主回调次序汇总逐字一致，单份 SHA-256 `98072d6c06bb465380a2bf59f930a170725cbaf20c312598318eb6ee63d1a2af`。实际 PS/2、部署策略、认证、串口开销、故障根因、普通用户程序和双固件都未实测，不勾路线图。
