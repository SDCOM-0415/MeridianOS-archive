# 受保护凭据读端：宿主和内核试链

2026-12-31（UTC+8），主仓 `e2a6b84e324706cdf4934835516cdfde2358ec40`，树 `668a9e92ea52a3dcc0630f77118fedf61f7097bc`。Linux x86-64 云容器；Rust 1.85.1、GCC 14.2、Clang/LLVM 19.1.7。没有使用真实账户、介质、固件、QEMU、ISO、用户会话或登录提示。

在匹配的干净主仓检出中用仓库工具链（裸目标须有同版 core）：
```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 \
  INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 \
  installed-login-password installed-root-base > build.log 2>&1
bash "$T/coff.sh" "$PWD/build.log" "$W"
CC=gcc OPT=2 bash "$T/host.sh"
CC=clang OPT=0 bash "$T/host.sh"
```

- COFF 试链使用实际已装系统的链接输入，保留原只读受保护记录 C 入口、Rust 存储读端、现行 libcperciva PBKDF2、恒时结果比对、BearSSL 原实现及唯一的 libcperciva COPYRIGHT。没有执行试链二进制。专用库未链接进标准部署 PE 或任何普通内核／Live／用户映像；该档 PE 692736 B，SHA 与基线相同 `d4b18d1a1bfc268f5c47c696e5806aee2e5496c055317d356daaf899a09f43d8`。默认请求目标没有登录文件档时明确拒绝。
- 两种编译配置各 1450 个宿主断言（A/B 各 725），使用现行 C reader、内核 ext4 身份判定、首账户编码器及实际算法；仅设备与调度／拥有者回调用合成替代。A/B 逐字段拒绝 400 次接收槽改写；重算样本摘要后再拒绝 256 处非规范头部。独立授权撤销后不返身份、失败不重用、过期拒绝，核验前或供应商实际 PBKDF2 执行中撤销不产出 Checked；原消费路径拒绝复取。有效样本只验证返回 Checked，不会兑换会话；所有测试获得的实际工作者授权都是零。
- 这是内核侧核验库前置环节，不是实际的保管方、凭据来源、固定 logind 交接或根卷的双固件验收。没有修改路线图。

全量日志 SHA-256（仅保留哈希和结论）：
- 复跑构建通过 `a43262b8eef2481a6af814c63ad5b973c931cf75ba9aee801797624f04cd69c7`；试链通过 `0ec9b8586f285e559ff0926615343db41a62d8aaa36bec8274bf273bdc9e0165`。
- GCC O2 `6161b9b0b570d01a828e5d0a1e76dd8fad435f19543da15bf3b9584c4b27bfe1`；Clang + Rust O0 `ba47770772b668b4af38f3347f120fa8ef7d570cc15990d061eefd278c4ae746`。
- 初版试链失败：缺 `memcmp` 和 Rust 动态切片长度失败路径，日志 `57103c00e299885cadd0d406f87735d7640a33de1ae73b3406724979c85ea33c`；改为 SDK 私有 COFF 支持和固定长度交付后通过。早期宿主脚本尚缺测试入口未运行，日志 `0ba52a1472e27e64cc4bb9b91b8409428de314b93ac93457144b83f3d89ced3d`。默认档拒绝日志 `707fb99c7232c0b5f1a0946c99ea8b8e799345e9243ef8da0d081551bea5e8b4`。
