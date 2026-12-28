# 3A-4：logind 映射封存前的内置授权复核

2026-12-28（UTC+8）。主仓 `0961bfcf4b98d99277df2337fef717b9f9cd6dd7`，被测树 `993487a1b2f5afd3a2b12a6a7e5b5f8df340f4d8`；对照 `5e58bc325d3d22867be6beae82a3f5c03086d634`。只验宿主内核事务及未封装部署模板，**不是启动、服务就绪、登录或阶段验收**。

独立 Linux x86-64 容器，GNU Make 4.4.1、Python 3.13.5、Rust 1.85.1、GCC 14.2.0、Clang/LLD 19.1.7。宿主目标 x86_64-unknown-linux-gnu，部署构建另用 x86_64-unknown-uefi 与 x86_64-unknown-none。主仓 Makefile 工具版本 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。本批未运行目标 ELF、QEMU、固件或真机；未生成引导介质、操作磁盘或使用加速器，无来宾截图。真实认证提供方未登记，logind 仍以 `Service::open_installed(None, ...)` 启动，不能借本次测试声称已就绪。

## 宿主对照

从本证据目录运行。BASE 和 SRC 分别是对照和被测源码的绝对路径。

```sh
python3 tests/scope.py "$BASE" "$SRC"
python3 tests/run.py "$BASE" --reference
python3 tests/run.py "$SRC"
```

- 运行仓内 Book / Security、预留与撤销、父身份及 20 槽复核、子项发布事务与 IPC v1 实现。临时模块追加宿主断言及观察点；仅在测试进程内设置初值。挂载、设备的前序就绪位是输入值。调度与停泊、借卷、映射、终端和凭据方均为夹具；不向系统登记提供方、不传凭据、不发送 READY 或 STOP，不分配会话。外部来源对照使用同一套记录生成逻辑、不同的内部登记标志，不是独立提供方的集成测试。
- 两组分别为 Rust O2 + GCC O2、Rust Oz + Clang Oz；Rust 打开溢出检查。C 编译主仓读取端的摘要函数及配套 BearSSL。流程测试仅用单字节角色样本，独立计算样本摘要，不把样本当作可执行镜像。
- 所谓“提交后变化”由宿主观察函数在内置提交返回后主动改变输入或私有测试状态。真实提交函数只设置内部提交位，单 BSP 保护期间禁止重入。**下列差异只说明代码在指定合成交错下的复核范围，不证明真实部署能发生该变化，更不是攻击复现。**

每组结果一致，以下均为每组计数：

| 范围 | 对照 | 被测 |
|---|---:|---:|
| 49 项人为改变后，直接调用发布事务仍产出 PID | 49 | 0 |
| 60 组往返中，登录角色事务发布 PID | 46 | 2 |
| 同 60 组中，失败后销毁暂存映射的次数 | 11 | 55 |
| 同 60 组中，三角色停泊与唤醒配对 | 180 | 180 |
| 另 25 组已发布、未 READY 的失配后，仍通过 live 查询 | 25 | 0 |
| 这 25 组中，取得受保护文件借用资格 | 0 | 0 |

1. 直接发布测试：原停泊、父及前置任务、预留状态、卷、终端或凭据方检查返回变化 9 项；绑定身份、父身份、三流对象、登录程序摘要 24 项；任务、授权字段、状态及解绑 16 项。另有缺任一提供方 2 项，以及内置/其他标志各 6 项（正常、两处拒绝绑定、绑定后失效、启动块失败、封存失败）。确认存储角色及其他来源成功路径仍先封存再提交；失败不发布父子关系，已尝试发放的序号不回退，重复释放不重复解绑。
2. 往返测试运行原 `spawn → launch → stage → publish → 返回`。覆盖上述 12 项正常及拒绝路径、44 项提交后变化和 4 项借用异常。排除前述 5 项有关调度器保留契约的强制查询失败，不声称验证真实调度器失约后的终结行为。被测仅两个正常对照发布；55 项回收同一暂存映射后才唤醒，3 项借用失败、缺暂存或样本摘要不符未建映射。检查每次调用返回后无遗留票据、暂存令牌或待取结果。
3. 未 READY 的失配：正常发布后再逐项改变绑定身份、父身份、流对象、登录摘要，另测解绑。24 项数值恢复后再查仍被拒，解绑项不重新绑定。每个场景结束时实际宿主 IPC 账本主体和端点均为零。源检查确认变更限于三份内核源码与现有主题文档，相关四个链接有效；凭据、控制台保管和普通会话来源未新增登记调用。

关键输出（被测）：

```text
reference=false post_commit_changes=49 published_after_change=0 missing=2 resident_and_other=12 storage_in_order=122 ipc_after_cleanup=0
round_trip=60 storage_sequence=120 login_published=2 aborted_staging=55 park_wake=180 ipc_after_cleanup=0
published_before_ready=25 stale_accepted=0 eligible=0 ipc_after_cleanup=0
```

## 未封装部署构建

```sh
T="$PWD/tests"
cd "$SRC"
base() {
  make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 \
    PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 "$@" installed-root-base &&
    python3 "$T/inspect_template.py"
}
base INSTALLED_AUTHORITY=1
base INSTALLED_AUTHORITY=0
base INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_LOGIN_FILES=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 PROTECTED_CONSOLE=1 \
  INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 INSTALLED_OUTPUT=1
```

三档链接通过；每档仅一个逻辑 256 B、磁盘 512 B 且内容全零的 `.mrdroot` 槽，无真实部署授权。kernel.base 字节数和 SHA-256：

```text
authority  647168 04c963354a99f9761eb43ef7ec30ecafaa13daeaa922d4489fc445811f19e46d
off        624128 0349777f046fdaf0dd1dd96442773b4e77a2eda49843dc5a7e72e7450977c28c
combined   716288 e5c71d9bbd72b5c50aff5e2b2c4c85e83d9edbcd0cbad8c8c0e1dc4c2d501005
```

对照同档模板，开启与组合档分别增加 1,024 和 1,536 B；关闭档最终 kernel.base 摘要相同（不等同于中间对象也相同）。三档 logind 均 14,258 B、0444、SHA-256 `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f`；init 均 8,401 B、0444、SHA-256 `c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3`，与对照一致。

## 全量原始日志 SHA-256 和结论

前轮树 `9e0543d2cb017ef5e98ba9ccee75cb3e0c5e2526`。夹具初次编译报 `E0364: dispatch is private`，修正可见性后报 `Start ... not FFI-safe`，补对应 C 布局。其后断言 `left: 302 / right: 202`，原因是漏计监督控制对的独立管理主体，改为校验三个主体和两个端点。前轮链接通过，但关闭档模板 624,640 B，多 512 B；改为传入局部布尔值并保留原返回布局，重跑三档。历史小集不计入最终通过数。两次关闭档构建命令输出相同，实际产物大小与摘要另由模板检查脚本记录。

```text
5d0d9dc6b7d211a2ccdab2e1b82bd5a5ab5f785d4aaed4ee70eed518812dbff5 源边界和链接通过
ae2e5019a57cb3f34579b975330b626f1b2b45d477c0ef18d7b79d7120751835 最终对照两档，合成交错结果符合预期
54b5c33faadf1d652042cb21c4a17c0759d5e8197b3633a0cf01c9a83649e7a7 最终被测两档，发布、往返与未就绪失配通过
53bde030ef975838ab2bdfbd490bd2876d27a47d8e170faa5c1dec85f633b749 最终授权模板通过
fee8ef4996a69241f79e554dc6e4649cfcc25812794027d0c9049649923c66b3 最终关闭模板通过
3f217f0f9bac285e626a50e9f7fbd43bea55af0079cc29b5652c83fb0c5ee807 最终组合模板通过
cccd1f2b6e59e42d77913bb607bda3276423c363d7b48202296f54e68ec60e0f 对照加入往返测试，符合预期
02b7d75d28c08b7fbbf3ba6343b7e055bc0b3f455865d43e7375b256c3162f7d 被测加入往返测试通过
084c60e930c16b68393c063d50f833b1e1289867ef70b156a29b041d1b893557 对照直接发布组复核，符合预期
3ffafa3042ec9e82131940801a0caceaa4c6a2684b9d002265d7a763feb849bb 被测直接发布及源检查通过
d75d71c3345889fc74a1a785cf464937a93874f919e5df557f9ed54a7f13bb38 被测直接发布通过
23dcf2109aee67f507d724fd99ab0cfe9d0997290b953bc1a781baf09cdce9ff 前轮对照直接发布，符合预期
b45240be40caa2c540753196ca3a1c2960b6fe66d23d211d6fd26a0f3f26c115 前轮夹具可见性失败
67abdc5c36fc5b72a61a7c0f46eb198233289b0594be9c8c43682013c9328648 前轮夹具 FFI 布局失败
2bfe197917dccf18c1d3027db4b2488f9f779c7cdfe0bfed698189a3ec0c52db 前轮夹具主体计数失败
623059b53075809dd4fb649763f8a608e7e4d658b61484126713c0ae0324c8aa 前轮夹具修正后直接发布通过
d97652e7ea69b82eaa5a32d19cd6b7b4a0a16910a880d0a4908e478e4a77ba9e 前轮授权模板通过
fee8ef4996a69241f79e554dc6e4649cfcc25812794027d0c9049649923c66b3 前轮关闭模板通过，大小不符预期
77bc5560dd8bdd91aaf6aa45ad739907de06099fb0e91d8b0e45add2df23cd98 前轮组合模板通过
15008de0c13b1d7fca9551ee885101f0a4d662c84a7f0f8fc1a8f4c041aed95b 最终三档模板检查输出通过
```
