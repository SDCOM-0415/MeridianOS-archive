# 3A｜D-028 单调时间只读查询（宿主）

2026-12-27 19:13–19:26 UTC。交付主仓提交 `ec2cc2be516490e941bee31fadd8962382aec599`；本组对照基线 `83f3d0456c37b884f7b2e8f0c6ab523dd22bf74f`，候选树 `2443df48e749474dbf563c93ddbb348ba0373872`。Linux x86-64 6.18.64 独立容器，GCC 14.2、Clang/LLD 19.1.7、Rust 1.85.1、Make 4.4.1。仅宿主单测和交叉构建，未启动 QEMU、目标进程或真机，无加速、来宾日志或截图。**不是登录、真实硬件调用、精度或阶段验收。**

**结论：** 编解码、SDK 纯值辅助、时钟叶函数和构建回归通过。默认关。固定 Shell 和另选的固定前台程序沿用已有会话检查，增加可选操作 12 与 INFO 位 12；只接现有内核 getter。操作 2、状态 12、入口记录、句柄和截止单位未改。现有程序不会自动调用它。只做源码核对和链接，不声称在实际会话中取得 INFO 或样本。

## 复现

从候选主仓执行，`QA` 指向本记录的仓外测试源码目录，Git 须可读上述基线。工具缓存由 Makefile 按 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 份内容摘要复验；Rust 须有宿主、x86_64-unknown-none 和 x86_64-unknown-uefi 的 core。

```sh
export VERSION=dev SOURCE_DATE_EPOCH=1798050328 REPRODUCIBLE=1
make tools
make -j3 all check sdk-dist iso usb
bash "$QA/run.sh"
p() {
  make -j3 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
    NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 \
    "$@" installed-root-programs
  sha256sum build/installed-root/kernel.base build/installed-root/mrd-installed-programs
  llvm-nm -u build/installed-root/boot/process.obj | grep -E 'clock_(resolution|monotonic)_ns|os_ticks$'
}
p
p INSTALLED_MONOTONIC=1
p INSTALLED_MONOTONIC=1 INSTALLED_COMMAND=1
p INSTALLED_MONOTONIC=1 INSTALLED_COMMAND=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1
p INSTALLED_COMMAND=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1
p INSTALLED_MONOTONIC=1
p
```

同路径先检出原版、用独立干净构建目录执行默认及上面第 1、5 次部署以取基准散列。之后在同一源码路径用全新构建目录执行候选，各部署选项原地来回切换。另检查 `git diff --cached --check`、新增文档链接、围栏、勾选项未变。

## 宿主抽查

- `run.sh`：GCC/G++ -O2 加不可恢复的 UBSan、Clang/Clang++ -Oz；Rust 宿主 opt-level=2/z，C17、C++17、Rust 2021。两档均从分发 SDK 编译 C/C++/Rust 的 x86-64 ELF 裸机及 UEFI/COFF 对象，核对查询对象只引用两个时钟 getter。CI 配置、工具和主仓测试目标不改。
- 旧版 / 关闭 / 开启 × HOSTNAME 关 / 开 × 两种编译档：12 组编解码。每组从 0–11 号请求变出 840 个调用字，对照 211,680 个回包形状以及原启动块。相同 HOSTNAME 配置下旧、新关闭、新开启三者输出逐字节一致。旧版和关闭档直接请求 12 为 UNKNOWN；错误版本仍 VERSION；开启时无效选择器、高位或冗余参数为 INVALID。时间查询不传地址。等待与流截止仍为 tick。
- 每个开启组合：1,120 组 INFO/选择器，16 构造、1,104 拒绝。INFO 是输入夹具，不是运行任务。缺位、状态失败、缺基础位、SPAWN 不带 WAIT、非法选择器不构造；合法未知位忽略。3,724 组回包/选择器，三语言解包与编解码形状一致；C/C++ 无效输出指针拒绝，失败保持原值，Rust 返回 None。九种非法构建选项按预期拒绝。
- `leaf.rs` 原样引入本次只读查询实现，连接 `clock.rs` 与 `src/arch/x86_64/clock.c` 的宿主路径；只有 `os_ticks()` 由测试控制。8 种频比各用独立宿主进程，每种 17 组计数，用独立 128 位算术核整段向下取整、单拍向上取整与饱和。另测零样本、重复读、墙钟前后移动、未初始化、非法及重复初始化。未初始化两项均 UNAVAILABLE/0；周期和无效选择器不读计数；成功取样只读一次。源码 `RATE` 只能从零原子发布一次，两项都用同一个 Acquire 读取端，不能在调用间换频比。
- 当前 PIT：名义源 1,193,182 Hz、整数分频 11,932；100 拍为 1,000,015,085 ns，不是名义 1 秒，也不是取整周期乘 100。周期上取整 10,000,151 ns 不是硬件精度、补偿丢拍或实时保证。

```text
typed INFO request cases=1120 accepted=16 rejected=1104 OK
clock 1193182/11932 ceil=10000151 cases=17 counter-reads=29 OK
0..11 HOSTNAME=0 vectors old == closed == time
0..11 HOSTNAME=1 vectors old == closed == time
```

## 构建回归和中途失败

- 干净默认构建成功，surface、boot-map、TTY、console、shell 与 23 项 Python 单测通过。Python 的 QEMU 参数测试不是实际引导。18 项默认 .EFI/.img/.iso/.bin 对照相同；Live 1,018,368 B。关闭档 7 件（部署 PE、宿主配套工具、五份程序）和旧 HOSTNAME+命令档 4 件（部署 PE、宿主工具、Shell、前台程序）均与原版同路径 SHA256 相同。选项打开时只有部署进程对象新增两个 getter 引用；关闭后不再有。第 6、7 次复原各自 PE 及配套工具。
- 第 1–5 次 `kernel.base` 摘要（按顺序，后两次复用第 2、1 行）：

```text
a7c61c97d7df1b8fcbc068691a1f0fd8220b8574736f11417f0bc1ca1595586c  632832
d0bc7ef9adc9be06a9687ca242d3ff812db2a5145f737367dad8116880a7d033  632832
868c19a53c62ab2d564fa1b82440c68fe1938a33a536edbb6b1ce30687403b5c  650240
f2d1827a3905f3b32909e2d4450975e4f16db8aa7d57b83e9b9641298432ebd9  653824
131c775253325588448404cc053e0c26b65761849fbc6e2c761a096695be9301  653824
```

1. 初次在两个不同源码路径比较，关闭档宿主工具 `mrd-installed-programs: FAILED`，PE 及程序相同。查到工具含绝对编译路径；同路径重编一致，不宣称跨路径工具可复现。另有一次检查误用 SDK 根下 BUILDING.md；更正为 `share/meridian/BUILDING.md` 后文档、头和 Rust 定义均与源码一致。
2. 中间树 `8b75c61f` 加入 SDK 构造器后，关闭档 PE 和配套工具出现差异，PE SHA256 `f4bb93b4f27d03e4b96e0906858aeacc2e2241cdf62c63b3a1f54c64cd9c6638`。链接图显示 `native_abi`、`process` 各带一份未用的 `monotonic_ns_request`。Rust 纯值辅助标注 inline 后重新干净构建，同路径对照恢复；最终宿主专项重跑通过，未采用中间候选。
3. `LOGS.sha256` 只列原始日志摘要。base 为原版；new / same 和 test-1 为首次候选与复核；query-sdk、test-final 及 preinline 为加构造器后、修复前；final 为最终复跑。未附原始日志、构建产物或打包中间物。

另从交付源码树按标准流而非命令档构建，共开 `INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 INSTALLED_MONOTONIC=1`，`installed-root-programs check sdk-dist` 通过。未封装模板 636416 B SHA-256 `09bb7180aadbdc8dc180f37e9dbd836bc68ebcb53bdae70e48a958f04905c397`，5 个宿主程序、23 个 Python 用例通过，完整日志 `389e07c0aaae89a0f75b97d8bc3b29c09f1957966fad4e2c9aa2d863b2e73c99`。轻量复跑清单 SHA-256 `01e9159040d0a0657dbd6411eaf58a69c02759de0f3528f83f5870db983af92d`，本次逐项通过；原始报告最终复跑日志 `cb5776062fcd2240ba0ab0c9ecb15ea7e002c1fb5dfa0631ce57a91897245e28`。未实际运行目标程序或来宾。
