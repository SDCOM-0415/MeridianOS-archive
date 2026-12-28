# 3A / S3-RUNTIME-1：固定前台程序按序读取 D-028 启动参数

2026-12-28（UTC+8）。主仓 `f611b49e9642bad2d10e6e3a6cf1b959e45b3b40`，测试基线 `c1521a36d76dee93f4173ce584f1b2758e44d31b`（树 `f16479997dbb5ccdb0eedd929311efd347c665f8`），干净基线重放后的候选树 `76a85fcafbaa0f650c7d937a8980e0fc54f40fbb`。Linux x86-64 隔离容器，GCC/G++ 14.2.0、Clang/Clang++/LLD 19.1.7、Rust 1.85.1。未调用存档仓的生成工具，Makefile 固定的 TOOLS_COMMIT 仍为 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

**仅宿主与静态验证。** 新增 C/C++、Rust 启动记录游标并在普通和收件箱两档 `mrdargs` 使用。未改内核、硬件门、角色、凭据、卷、密封记录或执行审批；没有封装或运行目标 ELF，不做 QEMU、固件、介质、硬盘和真机测试，无截图。本项不构成普通会话、抢占、IPC 或系统启动验收，不勾路线图。实际部署须按原流程独立核准新的程序摘要，不能沿用旧批准。

## 复现

干净的基线和本批候选分别放在相邻的 `baseline/`、`src/`，本目录的测试文件放在二者父目录。PATH 中的 rustc 具有宿主目标；RUSTC 指向另有 x86_64-unknown-none core 的同版 rustc。无需生成或执行系统镜像。

```sh
(cd baseline && bash ../build.sh)
(cd src && bash ../build.sh)
(cd src && python3 -I -B ../proof.py && bash ../verify.sh && bash ../borrow.sh)
(cd src && ASAN_OPTIONS=detect_leaks=0 bash ../sanitize.sh)
(cd src && ASAN_OPTIONS=detect_leaks=0 bash ../compare.sh)
```

## 最终结果

1. `build.sh` 只构建独立 SDK 与用户程序。对照 `proof.py`：sdk-dist 17→19、sdk-sysroot/usr 41→43、sdk-lines 31→33；各只新增 `native_args.h` 与 `native_args_v1.rs`，前两者另更新 BUILDING.md。原库与原有头、绑定逐字节不变。init、mountd、deviced、logind、普通/命令/收件箱三档 mrdsh 共 7 个 ELF 字节未变。核对三份变更文档的代码围栏、161 个相对路径及新增链接的标题；复核 README、roadmap、design、D-028 与 installed-system 的验收边界，没有改变相关决策。
2. `verify.sh` 将候选 SDK 分发件与未改的内核 `os_native_prepare_v1` 纯编解码器对照。GCC/G++ -O2 + UBSan、Clang/Clang++ -Oz 各配合 Rust -O2 / -Oz，共 8 档，同批用例不重复累加。每档：

   `PASS records=8252 steps=139358 empty=16975 rejected=8284 dual_reject=4102`

   覆盖 11–4096 B 每种块长，参数 1–64 与环境 0–64 全组合，也有 64+64 同满 4096 B、64 B 名字、空参数和空值、非 UTF-8、值内等号。核对首项、每项原块指针和长度、次数、环境查找不推进游标、取尽后重复调用。拒绝错位、截短、头部异常、尾项破损、计数和排序不符、重复名称、NUL、尾随数据。8,284 份拒绝记录中 4,102 份同时核对内核拒绝坏启动块；其余是入口记录检查，不把两种接口混为一谈。失败不改输出。独立字节库仍允许无参数和空首项，但 D-028 均拒绝。
3. `sanitize.sh` 额外将 C 字节库源与 C/C++ 测试调用方按 ASan+UBSan 重新编译，截短用例使用精确尺寸内存，结果相同。Rust 部分未作 ASan 插桩。`borrow.sh` 确认游标、参数、环境值、入口头仍被借用时，Rust 安全代码试图写原记录均在编译期被拒（E0506），最后一次使用后可改。C/C++ 仍要求调用方保证私有记录始终不变，游标和输出互不重叠且不得外部修改，不支持与其他写入者共享内存。
4. `compare.sh` 将新旧两版命令 C 函数编译为宿主对象。仅用内存记录调用字、短写内容与回执，原编解码器核对形状；不是实际用户门或登录。GCC ASan+UBSan 和 Clang -Oz 各自：

   `PASS host mrdargs transcript pairs=815 success=780 rejected_or_error=35 full_arg_lookups=24984->780`

   普通档、收件箱档不带/带 SEND，1–64 个参数、最长块，单次返回至多 1/7/64/256 字节；输出、LF、8 字节回执、关闭、退出值和各失败结果一致。覆盖缺操作、PID 不合、错向或冲突句柄、坏尾项、写/发送/关闭失败。成功组用链接包裹计数 `meridian_start_arg_v1` 的完整查找，旧版每参数一次，新版每次启动只查一次；这是调用次数，不是墙钟提速。环境具名查询仍会复核完整块。
5. 两套分发路径均通过 C17、C++17、Rust 2021 no_std 裸目标静态合并，无未定义符号或 syscall 指令（只查 SDK 测试组件）。原 `os_early_elf_plan_v1` 对四个新旧命令 ELF 均确认两段、两页、R/RX，末尾截去一字节均拒绝。两个新命令均小于既有 8192 B 限额。

```text
mrdargs      5714 -> 5946 B   1a28741e21b75e19afeb00375c3d692be8bc8cff7778b4bcbf731ed6ed94f08d
mrdargs-ipc  5971 -> 6146 B   c02073c777085a851ee8683e7d1664d44d50cba3863310f71304ac8650ab8ba3
libmeridian_bytes_v1.a unchanged  a0e2aae293ee8a2d6747ec649140a5c8be3b9c5f2d0d4c7b8728f937c1f011f3
```

## 初次失败与改正

- 试版宿主每档通过 8,251 份有效记录与 8,284 份拒绝；首次裸目标合并检查显示 `U memcmp`。单独比对测试客户端，重定位来自 `Result<T,E>::PartialEq`：测试中把 `environment(...)` 与 `Err(...)` 作不等比较，生成了切片比较依赖。改测试为 `matches!` 只查错误变体，未改 SDK、未链接宿主 libc；两套分发的裸目标检查均通过。最终另补一个 64+64 满 4096 B 用例并重跑。
- 首次宿主命令比较时 GCC 的 LeakSanitizer 在受跟踪容器中报 `LeakSanitizer does not work under ptrace`，该次不计通过。后续仅禁用泄漏检查，保留地址与未定义行为检查；不主张做过泄漏验收。试版到最终主仓补丁只增补 BUILD.md 的 SDK 头清单，最终按干净源树重建和复测。

## 本轮原始日志 SHA-256

以下为各次完整日志摘要；构建日志受并行次序和工具目录影响。失败、试版和最终结果均列出，不附全量日志或构建物。

```text
dde255429bfb7df4ae760db31db0205f1d4945c00ba20dd567b9e7d57c13666a  baseline.log
56ac6d4c9ba85e4ee8d000cec5e3eb5058758208aae740a15113bea3da67ea65  borrow.log
b3d1a05a78dbc57174739c2061422af1083bdde7d1017e0dcdcff8090007be6f  build-release.log
4d03467a906b9aa687d492d784ff142d411507e74f667a2dab60b3a4cd2d9b9d  candidate.log
829aa967970cdf8543f2406444c077ef0d51ee4d4ed0138176ea0b9aa7affd7d  compare-final.log
829aa967970cdf8543f2406444c077ef0d51ee4d4ed0138176ea0b9aa7affd7d  compare-release.log
178748b077a552f97fde7a1784bb111c6db70e3e5be5e0287b726a596f9265c5  compare.log
db3212c6a69b3696d79148052d3f91904fb65188de50fdc6383d94a8d59ab448  inspect-link.log
43854943302444c30eb42275f705d07e0b4bcaf117d6499bf50f80fbfd39ef1e  proof.log
64c68fb8c4f5e832f10139a81128ea59840f4fb4f98532c20dd17fc330bac65f  replay.log
7337f5f7ead8a6b8b8ebf16576da446853857dd8f4d1ac42ac886db109651172  sanitize.log
e476bf37cfd240742521af7dbc734f73e338d20e61c0671d7e6e17b54f5179bc  verify-final.log
9c37e1730ebd37253fe7529ec9676a7d776f9fb67c188a16219375b5eb0e9031  verify-release.log
700d32ac4eaa4264309ab7530bdc8b58c880c9cc81dc2d087d23f301deee1f0f  verify.log
```

根代理独立检出后核对候选树并重跑 8 档解析；Rust 不可变借用的独立日志摘要与报告相同。初次独立 ELF 形状复核缺少已构建的基线文件，夹具报断言；该轮只将前置解析计为通过，不把形状检查计为通过（完整日志 SHA-256 `9f09471b738b502e2db767adc6525215e7e1085ca7228531e39a451a824cc4d6`）。最终形状与静态验收结果来自上述具备完整基线的重跑。
