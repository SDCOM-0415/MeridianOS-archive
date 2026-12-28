# 固定 logind 无真实核验交接时的负向对照

2026-12-28（UTC+8），隔离 Linux x86-64 宿主、Rust 1.85.1。主仓 `38eb4df5935e84391de286bad50c19cf70b9abf1`、树 `596d97acdab9bf91ff2213e4e6e86554be5330a5`。没有主仓变更。

在所列源码树根目录运行 `bash /证据目录/host.sh`，在独立临时目录链接真实 first_account、logind 库和固定入口的私有 `run` 聚合。仅普通控制与时钟使用内存回包；不调用入口 ABI、不建立真实服务、账户、凭据、会话或授权，也不访问受保护文件或外设。

O0/O2/Oz 三档各覆盖三个分支：已有 STOP → 退出 10，只有 RECV；合理时钟但没有真实交接 → 退出 5，先 RECV 后 TICKS；饱和时钟 → 退出 6，同样先 RECV 后 TICKS。均未发生 SEND/READ/SPAWN，没有发 READY。完整宿主日志 SHA-256：`3e30a7ce5098f544de516aa0387d492b45012e5ea20c270fe4c493cde29bbc77`。

普通 IPC 生命周期另见同组 `IPC-LIFECYCLE.md`（源码检查，不是新增运行结果）。这两个记录均不代表真实启动、普通登录、受权用户进程 IPC 或持久写验收，没有 QEMU/截图，不勾路线图。
