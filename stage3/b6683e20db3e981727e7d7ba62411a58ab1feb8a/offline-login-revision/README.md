# 离线登录记录修订核对

- 日期：2026-12-28（UTC+8）
- 主仓：`b6683e20db3e981727e7d7ba62411a58ab1feb8a`；基准 `d9d203a053a3fb990ab3fa35c777241442aa52e3`；候选树 `b437143b0235b83df6efb4e529f422249d021c3b`
- 环境：隔离 Linux 容器。Rust + LLVM/Clang；宿主测试，未运行虚拟机或真实登录。

## 执行与结果

1. 从主仓根目录，以仓外 `D` 和已有 x86_64 Rust 目标的 `R` 执行 `bash build-matrix.sh`。独立存储库依照主仓 `docs/ext4.md` 的离线选项，GNU / bare / UEFI × O0 / O2 / Oz 九份离线库编译通过。第一次 Clang 用 UEFI 三元组直接编译归档 C 依赖时报告布局不匹配；重新以对应 COFF 三元组编译依赖后通过。未链接完整 UEFI 程序。
2. 在宿主对 GNU 三档实际库逐档静态链接运行测试：`rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level=$opt -Coverflow-checks=yes --extern first_account=$p/libfirst_account.rlib --extern logind=$p/liblogind.rlib --extern login_password_slot=$p/liblogin_password_slot.rlib -L dependency=$p revision-compare.rs -o compare && ./compare`。其中 `p=$D/build/x86_64-unknown-linux-gnu-$opt`。每档 1396 项；布局 A/B、两个等候阶段、期限精确边界、换代/缺失、每个投影字节单独变更。
3. 在基准与候选分别不传 `os_ext4_login_slot`，编译同名 `login_password` 对象（`rustc --emit=obj --crate-type=rlib --crate-name=login_password`，沿用依赖和目标）后用 `cmp` 对照。九档对象逐字节一致。没有重建默认 ISO，也未改它的接线。

快照为合成非秘密元数据；仅使用锁定种子和前 136 字节格式投影，没有任何密码、完整验证记录、保护控制台输入、可信提供者、会话授予或已安装镜像测试。不勾路线图。无图形/来宾步骤，故无截图。`summary.log` 保留关键行及完整日志哈希。
