# S3-INIT：独立原生 init 程序与监督核心的宿主验证

2026-12-26 UTC。主仓提交 `b4fde99a9c2d7f09bc423da92e91214c595ba621`；复测基线 `d0836651c8039388ccf9d910cc0cccf93d0bb735`，独立候选树 `09237a215def9943d3f4f86f0d7f8e09a9a82a5d`。早期试编基线 `7afe47bdd433f8effb572a7ed644ac8ee89f5c53`。

**仅验证构建、程序格式和宿主请求行为。** 没有运行目标 ELF、固件、QEMU、部署、来宾、真实磁盘或登录，也没有截图。原生入口读取内核准备的启动块，经寄存器约定调用和退出，但 D-028 启动头没有服务映像表，当前入口明确传空；没有映像准入、服务授权、标准流或完整系统调用时不启动服务。现有门仍只接纳内置时钟程序。监督核心的正向结果来自宿主传输替身，不是进程已经启动或 S3-INIT 已验收。

## 环境和复现

x86-64 Linux 独立容器，GNU Make、Clang/LLD 19.1.7、GCC 14.2.0、Rust 1.85.1、GNU Binutils 2.44。以干净候选源码为当前目录，`FIXTURE` 指本轮未公开的宿主夹具目录，`OUT` 指另一个不存在的输出目录。无需设备、特权、网络、引导或归档工具。

```sh
ASAN_OPTIONS=detect_leaks=0 bash "$FIXTURE/run.sh" "$OUT"
make -j1 native-init
cmp build/native-init/init "$OUT/build/native-init/init"
make -q native-init
objdump -d build/native-init/entry.o
```

- 第一遍为独立输出目录、`make -j4`，第二遍为默认目录、`make -j1`，产物逐字节相同；`make -q` 未要求重建。主程序 8,009 B、宿主模式 0444，SHA-256 `91af6ffea46f6075530e36d843b716640e7d6c8a287bafcf544b39c2a750cda0`。没有把构建产物或中间对象放入存档。
- `readelf -W -h -l`：ELF64 ET_EXEC、x86-64、无节表、2 个 PT_LOAD、物理地址 0。真实 `src/arch/x86_64/early_elf.rs` 的 `os_early_elf_plan_v1` 接纳完整文件，截短一字节则拒绝。入口对象反汇编复核 RDI=RSP 和 16 字节对齐检查、SysV 调用、EXIT、调用字与参数寄存器；这是静态检查，不是硬件调用验证。
- `host/check.c` 链接实际 `src/user/init/init.c`、SDK 字节及启动块、Rust `native_abi.rs` 编解码。宿主只替代 `mrd_init_call_v1`，按脚本返回合规的调用结果；每次请求经 `os_native_decode_v1` 和 `os_native_reply_valid_v1` 复查，模拟的子启动参数也交给 `os_native_prepare_v1`。C 侧 GCC -O2 + ASan/UBSan（不含 LeakSanitizer）与 Clang -Oz 分别通过，下列计数为每一组，不是两个编译器相加。
- `admission`：入口及长度、完整启动块、4096 B 上限、不同 PID、无标准流、空映像表、通道冲突、INFO 仅 0–3、缺错误流、短写。缺项不创建子项。`supervision`：按 mountd → deviced → logind 串行请求，逐项等待明确就绪和存活复核，控制超时、取消、拒绝创建、提前正常退出和故障均不误作就绪。逆序停止，指定子项结果只消费一次；清理 RETRY 按原期限附加一次 WAIT，未获结果不越过它停止其依赖。898 次模拟创建、886 次收取，差额是 6 个故意保持未收取状态的超时或持续 RETRY 场景，共 12 个未结子项；未验证实际外层接管。

```text
ELF_PLAN bytes=8009 entry=0x8000001000 loads=2 pages=2 R=812 RX=3913
DIAG init: service image bindings missing
DIAG init: services stopped
INIT_HOST_PASS cases=338 calls=19364 spawn=898 ready=889 stop=883 reaped=886 retry=9 timeout_ticks=896
BUILD_REPRO_PASS
```

## 构建隔离与文档

基线与候选各取未生成过 build 目录的干净检出，执行相同的 **dry-run**：

```sh
SOURCE_DATE_EPOCH=1798050328 make -n -j1 --no-print-directory VERSION=dev REPRODUCIBLE=1 all check iso usb installed-root-base sdk-dist native-shell
```

仅将各自检出的绝对路径替换为 `<checkout>` 后，410 行完全一致，规范化摘要 `f7ca56806b1338c43101952308ca1517c0fe55339a9838160f2de20861692372`。既有目标不引入 init；因此本批仅测新增的独立目标，没有将上述 dry-run 当作真实介质构建或双固件回归。补丁检查、反向检查、`git diff --check`、13 个本地链接和锚点检查通过，路线图复选行逐行不变。核对启动手册、设计和决策，未新增进程 ABI 或更改启动顺序。

## 失败与修正

- 最初 Makefile 多规则合并后 `$<` 取到 SDK 头而非 C 源，LLD 报 `unknown file type`。改为从依赖中选择 C 源，重建后通过。
- 首次 GCC 宿主运行结束时报 `LeakSanitizer has encountered a fatal error`，容器不支持该项跟踪。复测只停用泄漏检查，保留地址和未定义行为检测；不声称通过泄漏检测。
- 首次构建计划对比的候选目录已有六个 SDK 头文件，少 12 行复制命令。尝试 `BUILD=plan-out` 又被原有 `REPRODUCIBLE=1 requires BUILD=build` 拒绝。保留原约束，改为两份完全干净的默认目录，排除绝对路径后相同。

|日志（只保留摘要）|结论|SHA-256|
|---|---|---|
| `00-build.log` | 初次编译失败 | `589e92e1ba8baa4d159c345c13028427c95acf094e03049293e21f29409e34f7` |
| `01-build.log` | 选取 C 源后通过 | `8cfac2e089dde2997f10b2ce67db50619ca7285516998f9b130b07d26663ea78` |
| `02-rust.log` | 现有 Rust 编解码及 ELF 解析对象通过 | `dce0ce78d9245ef65a9161f84031e17d72892b8a99eeef5f09f30aa75ec11844` |
| `03-build.log` | 调整服务取消与回收后通过 | `c782bab1ac2f994d3a1a629dd1df49e635fa5678f638f5e2109b440a79fcd7ee` |
| `04-host.log` | LeakSanitizer 环境失败 | `c2afe47541c4dff569d8aa84304d87b277c110935d9eb54c03e9c34100a8f20e` |
| `05-host.log` | 早期基线宿主两档通过 | `df91361c6880077e746089a0b4497a7fbe86ae0b6a641dc7fa07f3386dc72f98` |
| `06-host.log` | 最终候选宿主两档及解析通过 | `5ab549e7bed9032b71fc650a1e5a698c13fd41a06869180c72e663188217d613` |
| `07-build.log` | 最终候选串行重建及反汇编通过 | `f6d037af9b632a79d978bf0f6cc78f0d2eaeea99ee1c8d23db3b10b6c4f6c13c` |
| `08-base.log` | 首次 dry-run 基线 | `a0792d2d040019b5341041f7fca67339dfd8e49c2c20d7d7b414cd9d52bd2fdc` |
| `08-clean.log` | 首次 dry-run 已有缓存，差异见上 | `7871bbd3b43ddc0b9be07134dc00494136878a7373be55e0f1e944ebf30484d6` |
| `09-base.log` | 非默认输出被原约束拒绝 | `95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502` |
| `10-base.log` | 干净基线 dry-run 通过 | `a0792d2d040019b5341041f7fca67339dfd8e49c2c20d7d7b414cd9d52bd2fdc` |
| `10-plan.log` | 干净候选 dry-run 对比通过 | `3cee0d83f8e350943a4c0d333bd57b4c7f67021da3aaab5ef2f9965fe47d64d3` |

## 主代理独立复验

首次在未加载项目工具链的环境执行 `make native-init`，停在 `clang: not found`，日志 SHA-256 `7b426ffcd8198d47ba2d8485c6b5e5ff75a4555fe386f6e69dc1d019e19a2774`。加载项目既有 Clang/LLD 19 环境后，以 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 native-init` 重建成功，日志 SHA-256 `7037457a4e09449d63e9c7637ddd5c1d0d461f3e9c58b3019be197f28a84fd19`。输出仍为 8,009 B、0444，文件 SHA-256 与前述结果一致；未执行该 ELF。
