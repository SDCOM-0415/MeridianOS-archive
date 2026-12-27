# 3A 子项：首次挂载读取的匿名失败观测（仅宿主）

2026-12-27 UTC。交付主仓提交 `0b55149f663ebeace241d124b3e54c37a2d8c3f3`。主仓父提交 18176b36a144b492ead4b43b65dd44172b802188，原树 828262aacd7212ff8576a446d311c63bb51aabbd，候选树 6fcf261eca395450a070707560371fc3ebed9ad1。交付补丁 SHA-256 d309d635b2a0016c2aa983119817467c13cad2372ee94b0b989c14252c8a74d8。已核对 10 文件、暂存差异、补丁重放树、主题文档新增表格和链接。**没有查明来宾的真实耗时来源，不是超时修复。**

## 能区分什么

- 仅独立部署档 `INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1`，后者默认关。160 B 的 BIND 与随后首条 184 B READ 的预算相互独立；READY SEND 亦会访问介质，不属于此观测。只记录已有时钟和有限状态，不引入新时钟调用、身份、路径、载荷、地址或凭据。经固定 `PINS[4].0` 角色核对；这不是新建或提供授权。
- 仅在 `main.c:165–180` 原 wait 成功、stop、所有任务排空且 init 非正常退出/非零后，允许一次 `INSTALLED QA: first mount op cause step route io spent pre post`。未进入准入时钟前、未完成排空或首轮成功后出现其他失败时可无记录。没有一行不能当作通过。
- `op=1/2` 对应绑定/首读；`cause=1/2/3/4` 为返回超时、其他错误、成功后的 TICKS 晚到或逆序、排空时未闭合。4 不证明该请求失败。step 1 准入时钟，2 已提交槽，3 调度器已处理 PARK，4/5 首轮 pending 已进入/已通过时钟检查，6 采样已返回，7/8 第二轮 pending 已进入/已通过时钟检查，9 成功返回后待 TICKS。时钟通过不表示整轮校验通过。
- route 1/2 下一调度为控制台/非控制台；+4 只说 PARK 到首轮 pending 前见过别的调用方被选中，不推断序号或目标仍然有效。io=0 未见采样返回；1/2 失败且未见/已见通知，3/4 成功且未见/已见通知，5/6 失败/成功但通知不可判定。通知不保证完成。spent/pre/post 三段为本次用户 TICKS→准入、准入→park、park→首轮 pending 的现有时钟（含调度与复核）。0 缺失，1 同拍，2 到 7 分别为 1–9、10–24、25–49、50–74、75–99、≥100，8 逆序。时钟有效位与数值独立，BIND 的返回 TICKS 不沿用。

## 排他性和局限

- `src/boot/installed/reader.c:254–268` 只允许控制台，借已安装 VFS，核验接口并回收；`installed_storage_broker.rs:574–582` 再验控制台，`installed_view.rs:54–58` BUSY 包住完整 step，阻止嵌套借用。broker:349–386 在前次 Hold 退出之后、下次 Hold 之前，只对 MOUNT、BIND 或 READ、fetch=1 包裹同步 `Mounted::sample`，没有延长临界区。固定目录 `module_services.c:2108–2136,2207–2209` 只把相应存储操作绑定至该检查路径。
- `installed_storage.rs:130–139` 走 stable、check_both、geometry 和 recheck；`installed_view.rs:75–85` 强制单盘、根 ordinal=1、HOME B 和根同盘。两卷不是两块盘。块驱动 `virtio_blk.c:152–166,433–442` 窗口两端检查唯一盘和服务上下文，且在原 NOTIFY 和驱动起始时钟后检查该盘槽与上下文。多盘、两端检查不符、所观测通知的盘或上下文错误均无资格报作“未见”；仅属当前 BSP 同步路径。
- `scheduler.c:91–97` 要求 IF、当前线程为控制台、无 preempt guard。其 `prepare` 第 206、543 行将 console 的 priority 固定为 0；tick 在 417–427、389–396 进入策略，`sched_policy.rs:65–77,85–94` 不会因零优先级的 tick 触发调度。观测字节加载和存储之间只判断单盘和上述线程状态，读取 IF 的 `thread_context.S:89–94` 无调度；不存在 yield、park、阻塞或外部回调。PIT、键盘及受保护输入 IRQ（`interrupts.c:75,307–325,357–359,388–391`，`installed/console.c:147–150`）不调存储；可选的 edu_msi、rp_msix 默认关闭，处理器也不发盘请求。该 BSP 路径不能在观察写回之间另行置 UNKNOWN，故不加锁、不加 CAS。不得外推至并发驱动或可在 IRQ 读盘的未来系统。关档不改变策略与权限；开档有额外分支，不是零扰动时序测量。

## 宿主验证

Linux x86_64 隔离容器，无 KVM 或来宾。Rust 1.85.1，Clang/LLD 19.1.7，GCC 14.2.0，NASM 2.16.03。临时夹具均在仓外，无真实 I/O：真实 C mountd/SDK + Rust 队列、broker、采样控制、IPC，scheduler.c 与 sched_policy.rs，ucontext 替代架构切换，手工时钟调用替代 IRQ。控制器、身份、映射、VFS 审查、设备等由内存夹具模拟；有意只在临时夹具中接入 TICKS 与失败输出，不是实际用户门、真实授权、init 完整排空或真实介质验证。原始对照报告 SHA-256 6f3901a5ba8503e7e6e3aefb4c2973880ede206c5ddea80a4793c2da54061515。

1. `bash probe.sh 1 2; python3 trace-matrix.py gcc; python3 trace-matrix.py clang`。两档为 GCC -O2 UBSan + Rust -O2、Clang -Oz + Rust -Oz，启用 -D warnings 和溢出检查。已核对 C 服务、SDK、IPC 与 ABI 库无变化。每档 896/896 原返回、调用计数和调度结果与基线逐字节相同；184 例输出唯一目标行，712 静默（含非目标失败）。另 32/32 替代设备试验，反汇编未见真实 PIO 指令。全量结果每档 SHA-256：对照 5f00ae7a078590ce1eef695e423ba0887798a6787a4627280e0cb78e0d0cae1f；匿名行 7470afc295b099b6791451703a5e3d856c6873be0ade4a63bb483bb6bd1f5913；设备 d8d7e33b83ab4a3c9f1ad455144f92af26f7a0015e7d457c4f8b76a96b0c4028。
2. `bash context.sh`。原驱动 request + 原调度器上下文判断；PCI、DMA、PIO、磁盘、IRQ 均为模拟，主动设置 IF、guard 和线程。每档 156 例并核对窗口外、异源后同源、同源后映射失败、窗口中增减盘和无访问。单盘 map 拒绝，0 次通知→1 未见；单盘 stall，1 次通知、201 次原等待读钟→2 已见；双盘二者均为 0 不可判定。两档日志相同 b8704a007a16b9712acc0c1190f831570e38bc3fb39be94ef13b8fcff43bb574。
3. `bash clock.sh`。两档各 37/37 包括无 TICKS 的 0、真实 TICKS=0 同拍的 1、时差 100 的 7、清零与 BIND 返回时钟不继承、三态通知、反序、冻结、重复导出和阈值。日志相同 7ccb40e401c156ed398f5bcb37ab138e22c4691430342336093bd8bbf909df8a。
4. 关键对照（合成延迟，不是客户现场）：
   - `INSTALLED QA: first mount 2 1 4 1 0 1 7 1`：准入后至停泊注入 100 ticks。
   - `INSTALLED QA: first mount 2 1 4 1 0 1 1 7`：停泊后至首轮 pending 注入 101 ticks。
   - `INSTALLED QA: first mount 2 2 8 1 1 1 1 1` / `... 2 2 8 1 2 1 1 1`：分别为假设备映射拒绝、通知后超时，均不声称为真实引导原因。

## 构建、调试标识和原始失败

用同一离线 rustc wrapper（仅对 x86_64-unknown-none 使用匹配 sysroot），`make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 installed-root-base`，先省略、再依次附 `INSTALLED_MOUNT_TRACE=1/0/1`，最后再开 `NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 PROTECTED_CONSOLE=1 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 INSTALLED_OUTPUT=1 INSTALLED_LOGIN_FILES=1` 仅检查组合链接，不使用 PS/2 目标或真实授权。基础关档 643584 B，开档 645120 B，组合开档 711168 B；分别 SHA-256 58be2a6ac4ac4b0ad98d282657486e8be60af32ea2905d36bb0e0865f8706017、d5332fc6e5fcd49f757ff4d81f3ebb8654ab9b2419e43623a81dd9880d9b3630、231a505a47feef3c1fbc4e51b17fc9dc654bc300b705c7c4f203c4feb4cd6cf7。三项无效配置均拒绝：无授权档置 1、置 2 或 01。基础开关前后 main/process/reader/scheduler/storage 中 os_ticks 的 REL32 均为 0/5/5/10/4；PARK 钩子 46 B 叶函数，无 call/lock/回跳。开档 4 个内部符号、一个标签，关档无。组合档的进程对象读钟引用 7，不与基础 5 混报。

普通对照 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 uefi build/live/BOOTX64.EFI bios iso usb`，按固定提交与 11 项 SHA-256 离线校验归档工具。**普通默认四件均非逐字节相同，尺寸相同。** `python3 pe.py` 从 PE32+ Debug Directory 独立定位 CodeView RSDS，用 llvm-pdbutil 交叉核对 PDB GUID、age 和改动 C 源文件校验。共享 C 文件变更触发重编，Makefile:1460–1461,1578–1579 仍以 /Brepro /debug 链接 PDB，关档也保留源校验变化。未改构建规则去消除 GUID 差异。基线对关档：
- 部署 PE（643584 B）仅 0x886f0、普通 EFI（476160 B）仅 0x6d15c 处各差 GUID 前 8 B；BIOS（1048576 B）嵌入普通 EFI 差 8 B。
- Live EFI（1018368 B，余 13312 B）共差 20 B，即自身 GUID 8 B、嵌入普通 GUID 8 B、重算 PE_SUM 的 cksum 4 B。USB（67108864 B）两份 Live 共 40 B。
- ISO（20260864 B）三份 Live、一个 BIOS 和 El Torito 启动校验 4 B，共 72 B。按目录与载荷副本重算后原始镜像全部无其他差异，含舍入或填充差异。无改写。解析日志 098d6caee73e6718982c26cfe632af01b702325edf14525bfeb67f1848db3ed8。
- 初次无目标 sysroot 失败 E0463（0034861ddafdc7f48b1ea8eb2576ac58b1b9442f5513d83423a0c89127e5d36d），改用上述 wrapper。早期夹具符号/返回类型冲突、jobs 可见性错误（ed29ea1519f347a99035b7f6ee590f3bd0942a28ca9422e7f613a8de2177631b、580ff8cafb81debe7d5b2d7616509b0b737fe54988a84dfd0a9fbbb6b3af32fd），只修夹具。上下文检查初次误中宿主运行库 _start 在 __libc_start_main 之后的 hlt，改查两个夹具原始对象。早期直接 cmp 基线 PE 失败（5f9cd6ce3b2620d818431064a3018679cdc636610bfede8405efdb0241e7f2d2），原因见上。重复编译后初版对所有中间件直接 diff 失败（0322544306e00e7e291afd2e9c9acda63035d20726c2268e8061a50dfe96b42b）；`bash verify-switch.sh`（7785bd65a628cabb1b9eb7d41737c383decfb46f2d73ad1355dc76962aca6d4e）确认同一档两轮 PE、PDB、Rust 对象逐字节相同，三个 C COFF 对象仅文件头偏移 4..7 的编译时间不同；不把中间件说成完全一致。

## 建议的真实复测（未执行）

仅由主代理在公告独占窗口、确认当前树的授权与介质前置后执行。对同一合格只读夹具，保持原有隔离部署参数，仅增减 `INSTALLED_MOUNT_TRACE=1`（默认/显式 0 为对照）；各档完整重建并在原可信边界内重新核对，不能沿用旧二进制绑定、伪造凭据或跳过准入。单盘 A/B × SeaBIOS/OVMF × 开/关，每格至少一轮，串行固定 TCG、q35 和原 CPU/时钟配置，不输入账号或密码；重复出现差异的配对。记录服务是否到 READY、失败是否排空、失败行与 init 退出结论，未到首读或没有观测行标为“不足以归因”。只留合规匿名关键段，原日志仅 SHA-256 与结论；整批不超过四张审阅过的 PNG。若授权或固件前置不成立则如实标未测。不得把宿主、单次启动、静默或单一延时桶当作整条链路通过。

复核：69 项校验清单 SHA-256 `b3488e91d455ff2a2ce545443109b5fa27fd409f08572b494ef0d59bb1d1fb80`，全部匹配。交付树的相同代码通过 `make check`（5 个宿主程序与 23 个 Python 用例，完整日志 SHA-256 `4506df8dfa91b4b8a0a1489eb3ef4248348f56701e12e73a4e013267d823813c`）。在交付树独立重跑开关 0→1→0 的未封签部署链接，大小与哈希均复现，完整日志 SHA-256 依次为 `bb7279b82dcfcc5e8ff8eae7865332d1bfbfa36292703c0676bdc7fd3174b8f3`、`1cd530ae5e6ba9f58b6a09c017a5cce13c673b010a45e9a480e800d81df156e1`、`50424bba4b4012484b7c4030a2aa63b13a3dfd0b55144f0d60a079e29319e710`，均通过。不代表来宾已启动。
