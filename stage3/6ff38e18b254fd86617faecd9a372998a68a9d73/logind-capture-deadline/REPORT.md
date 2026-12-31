# 固定 logind：捕获与核验共用原绝对期限

2026-12-31（UTC+8），主仓 `6ff38e18b254fd86617faecd9a372998a68a9d73`，树 `a2b7b6f7b7cc6903bbec29620702f48bb9bd1c7c`。隔离 Linux x86-64，Rust 1.85.1、Clang/LLVM 19.1.7。仅宿主和静态产物；没有真实用户输入、账号、凭据、磁盘、固件或 QEMU。

```sh
bash "$T/check.sh"
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 \
  INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 \
  native-logind installed-login-password installed-root-base
```

宿主直接调用主仓 logind 服务，不替换截止计算、控制、失败清理或工作流；内存适配器仅观察传入的绝对拍和请求号，不可签发真实权限。Rust O0/O2 各 132/132：布局 A/B，频率低值、100 Hz 和上限，时间溢出、回拨、捕获时恰到期与过期、核验前到期、空轮询、错误/锁定、捕获或提交结果丢失以及原请求清理。允许的捕获和提交、核验使用完全相同的原拍；推进模型时钟不能延长它，报错不授予会话。

静态构建成功；同档原生产解析器确认空白 `.mrdroot`、内嵌 early 与独立件一致及五个不同的 x86-64 原生 ELF。与上一版比较非字节相同：logind 14258→14274 B，样本 PE 长度仍为 692736 B 但摘要变化，原授权介质不能复用。新未封装 PE SHA-256 `580b97e40384058061dfa81c5c5534fdc050376080d70c7d1bd680a88dc78919`，logind SHA-256 `f41b012c51b430a96e1e99bf1c9b6ba22ee80f571627334a350bf05bc9378b33`。静态解析复用[前批 read_inputs.rs](https://github.com/SDCOM-0415/MeridianOS-archive/commit/2436be12a44c91b92682ca63f86c3e89f09eaff1)，不生成批准或镜像。

全量日志仅保留 SHA-256：宿主 `bcf757d2bedfa1c7e797701a4d66cd0d93c905cfa00bc384e8bc41d85a9e96f4`；构建 `a4c3f51b58a02bdeb5b6e45b21ccd961735e8c999f4f3879b7df61273cdec6c8`；静态解析 `dc31d4770727ca1b757dcb6429777e683388c91b580552922958fa6ba92e88be`。初轮构建后比较旧 PE 时 `cmp` 如实报差异（偏移 389110）；随后改验新产物，不将不同二进制当作既有批准。此项没有接通实际凭据后端、固定任务交接、服务 READY 或登录；3A 不勾选。
