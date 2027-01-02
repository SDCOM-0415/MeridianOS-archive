# 独立开发档真实根卷首读计时候选：宿主与构建

2027-01-02 至 01-03（UTC+8）。主仓基线 1c56dc89116a99587d778e769c7e5e26be61cc7e，另有本地候选 patch SHA-256 7af0602e988ae3ca6e46cd1ea9e143f810d381a9e1cbc2df0eaeaa7bd1490cda，**不等于主仓已包含该候选**。Linux x86-64 非特权容器，Rust 1.85.1、Clang/LLD 19；未启动 QEMU，无截图。计时只链接显式开发档，复用首读两个待办快照、成功采样及现有服务时钟，在 init 就绪后报告；不改变首读或 READY 期限、设备 I/O 或部署准入。

- 宿主用原 trace 模块和时钟状态夹具，调用 clock/admit/queued/park/pending/checked/sample/returned/clock，然后读出两次，验证只输出一次。rustc --edition=2021 --cfg os_installed_dev_validation -C opt-level=0/2；两档各 7/7。正常输出 `4 8 1 7`；同拍 `4 0 0 16`；无起点、无有效样本、倒序样本、失败回包、回程超过期限均不可用。这些是注入刻度，不是来宾耗时。
- 构建：同上轮 root-dev-dual-firmware/RESULTS.md 的完整 installed-root-programs 开关与 q35 预置，make -j4 使用原宿主/UEFI 与 x86_64-unknown-none sysroot 路由。初次失败：动态 slice 分段引入链接不到的 Rust panic_bounds_check；改为固定四段后，第二次完整构建退出 0，kernel.base 774144 B，SHA-256 b9d1c620612aa03d8e6b082546d7bfc81c227f796abd0f7a12b5e38fa5873b9e。
- 下一步使用新同版封存的只读开发盘和每次新启动的独立批准；旧盘、旧批准不可用于这个新候选。未验候选双固件计时、未定位历史根因、未验证正式登录/会话/HOME 重启持久化，也不改路线图。

完整日志 SHA-256：

```text
e4d76e38d7c7458c57d6a063754b9df9e82a0ac866abc625db087f915bee4039  initial-build.log
f0f1ad08ddff8ebcc41561ff228b5aadffce9f32aa7c76b9fdc79556dadc0df9  corrected-build.log
ecd9ea9b92f82099bc2e219d20424b402d97312ff40dc20c752317584cef5dbd  host-final.log
```
