# 部署只读根：首进程准入与撤销（仅宿主）

- 2026-12-26，Linux 6.18.64 x86-64 隔离容器，Clang/LLD 19.1.7、GCC 14.2、Rust 1.85.1、Python 3.13.5、e2fsprogs 1.47.2、sfdisk 2.41.5。
- 主仓基线 `e04072e929dc23b5abfca810cc4f4d28fba2c216`，本次独立受测 Git tree `c5cbb121db4db4532594033d23d155db1ba18395`，精确增量 SHA-256 `d5e9f312fee3a1852cdff8fd9eb8c41f68ca6503969a32b63a215360c8d941a0`。不是后续子进程或运行库组合的验收。
- 不连接真实磁盘，不运行 QEMU、固件、特权指令或用户 ELF。无图形界面，截图 0 张。正例中的永久服务来源和 x86-64 进出门均为宿主模型；部署目录不含这些替身。不得据本报告宣称服务已启动、系统已可登录，或有任何路线图条目通过。

## 边界与结果

1. 专用部署 PE 590336 B，SHA-256 `267823c2d7ce6baed805d8429a2213c6d4d45bd3d40cbadd89af3edcd0480afd`。同时启用普通授权会话、句柄和 PTY 标准流时 PE 591360 B，SHA-256 `77b7e12d58fc24e2b7d295ff7931204adfceb90acf26f65184575748b08b64e7`。二者均只验证链接；后一组合未验证 PTY 传输。首任务不能调用普通会话发放器。独立 `init` 为 8377 B、2 段、3 页，SHA-256 `30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe`。旧介质验收不能沿用。
2. 初始参数解析及监督核心：GCC（ASan + UBSan，不含 LeakSanitizer）和 Clang 各 461 例，含 123 例局部索引。使用真实 SDK、Rust 编解码和静态 ELF 规划，传输为模型。正常 16 参数、290 B，无环境；拒绝不规范索引、重复和缺项。不能凭参数获取操作权。
3. 从严格部署工具的同批五个角色生成清单、记录和密封 PE。以普通文件制作只读 GPT/ext4，A 使用根上 HOME，B 使用独立 HOME。宿主以实际内核解析、只读 VFS、模块、存储提供方、IPC、调度器、页表管理、进程账本和硬件调用编解码联合测试。用户帧位于宿主受测内存，不写入硬件页表；用 ucontext 换栈、用回调模拟陷入。每种编译器和布局组合运行 19 个场景，另测两来源均未登记，共 80/80。每次五角色位图均为 61/61/61，**不授予执行权**。两份普通文件测试前后 SHA-256 均一致。
4. 每组各有 331 次拒绝：11 种身份或预留失败，以及 20 槽各 16 种缺失、错误归属、错向、错角色、重号、代次及复查变化。另测主体耗尽、剩两帧时建图失败和四个栈页逐页故障。均未发布主任务、未进入 HAL，已预留的权限完整回收；再次尝试可合法进入模型。缺任一来源或复查介质丢失时连任务预留也不发生。
5. 模型正例核对实映像加载字节、入口记录、16 字节栈对齐、任务及映射代次、错误方向拒绝、跨两页接收只改写七字节、错误流、拒绝虚假子 PID、退出码及一次性脱栈回收。无效目标、错误的子参数或继承表均在调用提供者之前拒绝。等待另查真调度器的挂起、唤醒、超时、取消、停卷和一度失效后恢复原数值；后两者不再进入用户门。这里没有创建真实服务子项。
6. 容量正例为一个模拟门的首任务加七个只运行内核回调的普通任务；八份映射、32 个工作栈页、16 个 IPC 主体、16 个端点及 128 条消息可共存，越限拒绝，退出未收取时不复用槽位。收取后工作栈和用户帧恢复。独立 IPC 测试每种编译器每档重复 64 轮，普通档仍为 8 个端点；部署档 16 个。两档同为 16 个主体、每端点 8 条。没有改变 Live 或用户 ABI。
7. 构建档隔离由 `host/isolation.sh` 对专用入口、只读借用、普通对象符号、实际链接输入和 PE 文本共同检查。详细结果见 [关键记录](KEY.md)，包括失败与未覆盖范围；全量输出只保留 [摘要和结论](RUNS.md)。

## 复现

从精确受测源码树执行。按项目提供 x86_64-unknown-uefi 和 x86_64-unknown-none 工具链，后者用于普通用户程序。此处 `T` 为当时的本地宿主测试目录（不随此报告发布），`D` 为外部新临时目录，`RUSTC` 可指向选取两种目标 sysroot 的工具链入口。工具依赖按主仓固定提交及摘要核验。不用宿主直接执行目标 ELF。

```sh
export TMPDIR="$D"
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
     PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 installed-root-programs
ASAN_OPTIONS=detect_leaks=0 bash "$T/entry/run.sh" "$D/entry"
python3 "$T/host/fixture.py" . "$D/fixtures"
bash "$T/host/build.sh" "$D/obj"
bash "$T/host/test.sh" "$D/obj" "$D/fixtures"
bash "$T/host/profiles.sh" "$D/obj" "$D/fixtures"
sha256sum "$D"/fixtures/{A,B}/medium.img
# 分别在两份新的受测源码目录中运行以下两项，保持 BUILD=build。
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
     PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
     NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 IPC_DISCOVERY=1 installed-root-base
bash "$T/host/isolation.sh" "$D/variants"
```

`fixture.py` 只在新目录操作刚生成的普通文件，`mke2fs` 用匿名内存输入设置 0:0，未写出打包文件。ext4 的生成时间等会影响整份介质摘要，比较同一运行前后值，不要求另一批元数据相同。测试工具只用于这一独立候选；后续真实子进程接线会改变 SPAWN 分支和预期调用，需要另行验收。
