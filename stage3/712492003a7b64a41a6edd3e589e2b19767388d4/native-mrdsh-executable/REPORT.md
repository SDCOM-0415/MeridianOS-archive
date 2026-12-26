# 3A-4：原生 Shell 独立 ELF 与受限标准流入口

- 主仓提交：`712492003a7b64a41a6edd3e589e2b19767388d4`。2026-12-26，Linux x86-64 隔离容器，Clang/LLD 19.1.7、Rust 1.85.1（目标 core：`x86_64-unknown-none`）、GCC 14.2.0。仅交叉构建、宿主合约及非活动映射测试。未运行 QEMU、来宾程序或硬件门；无加速和截图，不构成登录或持久保存验收。
- 本轮独立重放基线 `81719fba37b37c90945fa18de914a421ae02a5cd`，候选树 `f635a0c55ee377e9ee33677f3e71695f495edaca`。初期开发验证基线 `6ff04818aaa819b570d00d681b3f9a0b54c74ba2`。下列结果以重放候选为准。
- **通过：** `make native-mrdsh` 构建 `build/native-mrdsh/mrdsh`，宿主只读 0444，16,384 B，SHA-256 `c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a`。这只是 D-029 `/bin/mrdsh` 的候选，未安装或授权。并行和串行两次全新构建逐字节相同，第三次不重建。旧 `native-shell` 仍是无未定义符号的 REL 组件；`native-init` 输出与先前构建相同。

## 核查内容

1. 用现有 Rust `os_early_elf_plan_v1` 和 `user_space.rs` 检查实际交叉产物，未放宽格式。入口 `0x8000001000`；三个 PT_LOAD，R 3,232 B、RX 9,981 B、RW 文件 0 B / 内存 16,576 B，共 9 个映像页。GCC 和 Clang 宿主夹具各拒绝 16,391 份变体（全部短截、追加及头表异常）。用宿主提供的零页、空内核根和互斥保护调用原非活动映射、读写和撤销逻辑；每档 3 轮 × 2 份独立映射，复核 R/RX 原文及拒写、RW 初始全零及彼此隔离、四页栈双保护页和撤销，每档 108/108 帧归还。**没有**把宿主页分配替身当成真实内核分配或执行凭证。
2. GCC ASan+UBSan 重新编译 C，另用 Clang 链接实际裸目标 C 和 Rust 对象，均复用 SDK 与真实 `os_native_prepare_v1`、`os_native_decode_v1`、`os_native_reply_valid_v1`。宿主仅在程序传输边界代替汇编调用；并未在宿主执行目标 ELF。每档 3,388 次常规入口试验，另查错误长度与对齐；穷举 2,048 种已知 INFO 位组合，只见 INFO/PID/READ/WRITE，共核对 1,080,415 次请求。每种启动模式均拒绝 63/63 种错误回调组合。覆盖 4,160 B 启动记录、64 个变量、4,096 B 行、1–256 B 短写、512 轮会话重置对、无预读、取消、错误流背压和退场。英文、简繁中文诊断验证启动 LANG、临时赋值切换、单字节 UTF-8 短写和回退；不验证字体或实际屏显。
3. 仅标准流程序：`echo -- off` 和变量展开输出正文；`echo off` / `echo on` 在无终端控制时返回错误。`echo hello > c.txt` 和 `echo world >> c.txt` 无文件服务时均报错，无正文串到标准输出。`echo off > x` 报语法错误。无授权外部命令不启动，不从参数、路径、环境或 PID 推导权限。交互提示仅限 `-i` 且走错误流。正常退出保留 32 位状态。
4. 完整私有适配器回归：重用上一轮 `shell.c`，GCC ASan+UBSan、Clang 链接原 REL 组件、Clang 链接本目标循环对象各一档，每档 55,654 个会话、55,488 个事务组合，918,984 次请求解码、32,445 份启动块核对。覆盖重定向覆盖和追加、回显控制、启动失败回滚、短写、关闭/等待重试、提交或放弃。这些路径使用**宿主合成服务**，不表示程序已连到真实文件、PTY 或子进程。
5. C 静态分析和 C++ 头检查通过，栈用量分析对象与构建对象相同；最大 C 单帧 2,344 B，解析器序言另压入 6 个寄存器并留 1,128 B，非实机栈水位。独立加入初始化可写数据的负例按预期被 LLD 拒绝（`.data`）。干净基线与候选的旧目标 `make -n` 输出只归一化检出路径后相同。文档本地路径、两个新增锚点和代码围栏通过。未实际生成内核、部署 PE、ISO 或 USB。
6. **仍缺：** 普通登录首次任务到受控程序的授权、可继承标准流及 PTY 前台控制、受限映像发放与持久文件事务、实卷双固件重启读回。未动维护 TTY、内核准入或路线图勾选。没有把宿主结果当作来宾运行、安装或阶段验收。

## 复核命令

在源码根目录执行；`HOST_TESTS` 为本批宿主夹具目录，`OUT` 为不存在的输出目录，`BASE_CHECKOUT` 为同基线干净源码。宿主 rustc 正常使用宿主 std；若目标 core 独立安装，令 Make 的 `RUSTC` 指向对应裸目标 sysroot。

```sh
git diff --cached --check
python3 "$HOST_TESTS/graph.py" "$BASE_CHECKOUT" .
bash "$HOST_TESTS/verify.sh" "$OUT"
```

`verify.sh` 调用 `make -j4 native-mrdsh native-shell native-init` 和独立目录的 `make -j1 native-mrdsh`；用 `readelf -W -h -l`、`nm -u`、`llvm-objdump -dr` 与 `cmp` 检查，另用 `rustc --edition=2021 --crate-type=lib --emit=obj -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes` 编译宿主规划器、非活动映射和 ABI 编解码器。`graph.py` 仅比较 `all check iso usb`、`installed-root-base`、`native-init native-shell`、`sdk-dist sdk-lines sdk-sysroot` 的干跑文本。

## 失败与重试

- 初次映射测试退出时报 `LeakSanitizer does not work under ptrace`（日志 03），该次不计通过。本容器不支持 LSan；保留 ASan 与 UBSan，使用 `ASAN_OPTIONS=detect_leaks=0` 重新运行（04、12）通过，另按页账本检查归还，不声称完成泄漏扫描。
- 初期 C 默认 O2 产物 20,480 B，格式通过。改用与独立 init 一致的 Oz 后缩至 16,384 B，加入三语诊断后仍为同一长度。旧候选仅作开发记录，最终以 12 为准。
- 一次本地浅仓共享克隆不能检出更新后的 81719fba（`unable to read tree`），未进行该次构建。改用官方 main 独立干净检出和另一个干净工作树，补丁重放得到相同候选树，未改动远端。

## 完整日志 SHA-256

01–02 初始构建及宿主对象；03 失败；04 复测；05–06 空间优化；07–09 回归、传输和静态核查；10 三语；11 旧构建图；12 最终重放；13 二次补丁、文档核对。除 03 外均通过。全量日志、可执行文件和生成物不入仓。

```text
bbcbe933fa80d8d08e67cd4694c07473461ec95475e05b57362d7ad3b5f3c2ff  01-build.log
aa1a14fcc68e944c54d131e61fe155544f8298626e5f1e2049f0e04a66c1a0b3  02-planobjs.log
345fdd32a863df918645da9b64aca584ade277e3aff1ce78e56a0d442c2fe3e2  03-plan.log
1fec775619852f11123ae7ebaa490aea5bb135235bdbb5b8755a7f55095b5828  04-plan.log
e34bb639a4150f2b33706649c93b2621f238c4c1df77cb20f4d7fa7a2ca025a1  05-size.log
05a992cc789f9bca82d451a9a0168f23bdbb34fd8096c2f4493d8fb1fc6615ee  06-Oz-build.log
57dcba460cbf129e0fc32097aea4dd9d316833b8996a9fa669d651338dd64f12  07-legacy.log
4edef12944b8d9e74e8c0b0d6b23b4f4168a7b516ad1c9c889ac3d749b281a11  08-runtime.log
b35907b679cd8e949c1c77374bd30a78e5de6deb8510bec125ed3b48762565f9  09-static.log
3d578c9539f7f3ae2b364020a4d4f835a1751683a776b49fdc971d40939a0c7b  10-catalog.log
c820e81a035f61ce9eb3612bf656add2c13bc97f2f037233cf22e9744b169512  11-replay-graph.log
cdeabd63bd5fefcde46d19b5681a40aaf42da05825263b0f1aabb3e62b766e66  12-clean-verify.log
03c2e310fafdcd7999455b686f6f7c5cb0c4bfdd1cb16972283c542895bbeea6  13-apply-doc.log
```

宿主夹具 SHA-256：

```text
d4daec2e955a96089c90545ff561c32bf381689062dcba6f6ef53fc0c9054e5b  graph.py
044b59b8da9fabe717cd215577bb1fbb103e0ba81b33f43e415154ca1ad5a552  legacy.sh
67a5730ad8a6075c6893147106a5761e92e24e76f33737138a86be7216d7881b  plan.c
e6e2951c6ac14d6018f3debb9ad778b9b6ba9f937a06756cd32c2c98cdd96c40  runtime.c
8b9a1fb6207ca260683171b8978a615de723609d763c29163d288218b8eaace4  runtime.sh
c23835e3c6b08fabfe2a41b4c66243378e5719a7c3fa6337ff7aa62f1b891697  shell.c
ce8b8dd3e5c998a8323ac302aa51460a9cba6db222f64ae20351b6bad1ce2454  verify.sh
```

## 最终组合树的独立复验

在挂载及设备核对服务提交 c6454a762e4e59ddfabfa833145019727207e822 的等价树 d2efc5c54cf15d9953e1792d676c2dadb4f12f1d 原样重放 Shell 补丁，得到最终树 a5df715b9494c53b11262292eab3423f93d80b06。独立运行完整交叉构建、实际 ELF 规划、两种非活动映射、宿主编解码与标准流、三语诊断和三档旧完整适配器回归，全部通过。最终 ELF 的 SHA-256 仍为 c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a。全量日志 SHA-256 c82c64584188eb385cef67c875fde809c6f55dabdb70a7d456eb37964ae89e98。没有来宾执行或真实标准流、外部进程、持久写入验收。本轮测试夹具只在宿主留存。
