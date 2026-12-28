# 同代停止与撤销时关闭普通登录就绪

- 日期：2026-12-28（UTC+8）；主仓 `441933b75e54b960f310381533a2fd420c168e1d`；基准 `f9d42acae80407ddaa00820f03878774bb5626b6`；发布树 `abf23230cccfd0e754404cf6360ff270bb225f20`。
- 环境：隔离 x86-64 Linux 容器，Rust 宿主对照与 UEFI PE 静态链接，无虚拟机运行。

在源根传绝对路径：`bash /证据目录/test.sh "$PWD" /证据目录/simulation.rs`。读取真实源码的监督分支、关闭逻辑、身份值定义，使用一份惰性进程账本、IPC 状态和监督保护模型。启动/就绪/停止/撤销、无组/非主管/不获借用、停止实际入队与重复、同一进程的所有身份字段错配逐项覆盖，O0/O2/Oz 各 27 项通过。只验证原借用区结束后才写同代就绪位。没有凭据、签发者、普通会话、授权、真实服务执行或内核调度验证。

静态构建命令：`make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EARLY_ELF=1 EARLY_RUN=0 EXT4_PROBE=1 SHELL_LOCALE=1 INSTALLED_AUTHORITY="$mode" INSTALLED_MOUNT_TRACE=0 installed-root-programs installed-root-base`。候选 mode=0/1、基准 mode=0 均成功。关闭档 kernel.base 与基准逐字节一致（627,200 字节），开启档 651,776 字节，未封装。普通 Live ISO 没有重建。

此处改动现有监督入口规则，停止函数仍未接生产调用者；正常 Boot 监督轮询中的撤销已走同一判定。未复验来宾停止、子服务排空和会话清理，真正凭据来源仍缺失。不勾路线图。宿主无图形步骤，没有截图。完整日志仅留 SHA256 与结论。
