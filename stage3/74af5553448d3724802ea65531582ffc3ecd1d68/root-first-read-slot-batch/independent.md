# 根卷首读：独立回调计数复核

日期：2026-12-31。源码：74af5553448d3724802ea65531582ffc3ecd1d68，相对 e7cee44767f40018e858b716aaac7d7ddd34dc3c；分别在干净源码副本重放。环境为 x86-64 Linux 宿主、Clang 19.1.7 / Rust 1.85.1、O2，无 QEMU、硬件加速或真实设备接入。

由上一批固定 logind 宿主测试（存档同一基线的 fixed-logind-runtime-flow）派生，保留真实 process_native::dispatch、进程账本、挂载 broker 与模拟 ROOT/HOME 读端。只在模拟设备正常 current 回调中增加计数，在相关调用前后取差；按 A/B 运行 CASES=0 CC=clang bash host.sh。以下是完整调用往返计数（包括前后校验），四项均返回成功，A/B 一致：

| 路径 | 基线 | 候选 |
| --- | ---: | ---: |
| mountd 160 B 绑定 | 184 | 32 |
| mountd 184 B 首读 | 230 | 40 |
| deviced 160 B 绑定 | 238 | 48 |
| deviced 120 B 读取 | 286 | 58 |

完整日志 SHA-256：
- 基线 c2b2f674a7b00e8a48d657826c81cfdb6e9d02e2aacda696aa0326506d89e0ae
- 候选 5a6faeea4c2a4af494eb7fcbfdd8babda88798f73b3828a066e4b18d7e852dc6

这里只测回调计数与功能结果，未测盘 I/O 时延，也未复现或确认最初的来宾超时根因。测试末尾固定 logind 因夹具故意无线上运行能力而不进入登录；不把这条宿主覆盖算作生产就绪、真实 ROOT 首读或双固件验收。
