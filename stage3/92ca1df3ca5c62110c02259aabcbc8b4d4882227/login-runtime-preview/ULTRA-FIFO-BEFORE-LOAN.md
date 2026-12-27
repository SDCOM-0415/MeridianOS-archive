# 同一挂载读取先于登录映像借用：双固件结果

- 2026-12-27 CST，归属主仓 `92ca1df3ca5c62110c02259aabcbc8b4d4882227`，未合入组合树 `69941e4c409d5edd23b6747d1e7c30d99108eafe` 从分段观测树 `66cba572fa19e3261fb8862d59e431372a562842` 应用补丁；SHA256 `8f81f991987a00cff7dba8ab32e349ba014a8ecb95a61a17938e63f5b58149e0`。只在 login 创建票据匹配当时已排队的普通挂载 READ 时，在映像借用前花本轮原有的一次 FIFO 轮询，之后重新核对同一票据和依赖；未更改 FIFO 顺序、核验或原期限。
- 独立宿主夹具：带诊断、无 span、关闭诊断各 28/28，原两棵树各 28/28；合法模拟剩余一拍时原路径未采样即到限，候选交付完整 184 B；队首已有更早请求时仍按顺序，已实际到限仍失败，父请求或先决服务失效则不借用。不能当作真实启动因果证据。
- Linux 容器，完整构建：`make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-programs live-resources installed-root-base installed-root-tool`，独立 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso`，原部署档含只读阶段诊断。核对固定工具和介质 SHA 后，独占 q35 QEMU TCG，Legacy/UEFI 各一轮 ready-comparison；离线，合成只读盘，无键盘口令。
- **两轮均未进入候选负责的登录创建阶段**，不成立实际 FIFO 改善结论。Legacy 的 mountd 首轮 READ 通过，首个 READY SEND 在复查超时（`81 81 82 53`，时间分段 `3 1 5 2 4 4 2 2 2 0`）。UEFI 的 deviced 初次绑定通过，首次 READ 在第二次核对到限（`81 62 0 53`；`2 1 2 2 7 7 4 2 2 0`），同时 mount 后续 READ 后已有取时到限（`4 2 2 3 6 6 3 2 2 3`）。两轮 init 均退出 `reason=257 code=9`，不能归咎于尚未运行的候选路径。
- 桶含义见同目录已有 I/O 分段报告。UEFI 首读的采样与可观测读请求跨度均为至少 100 guest tick；它包含请求间开销和调度，不等于物理磁盘延迟。未见登录界面，未输入、未取终止设备计数、没有合格截图，不勾选路线图。
- 原始全量日志仅留 SHA256：运行 `42814d2f60fb2dfb3bde94bfd41fabfa24fe6608433d65aeea8fdcaab7c59d92`；Legacy 串口 `f3d81a12aaa014d85d7ec652e705217f713418e470bc86a478d8daf730d9a2da`；UEFI 串口 `1dabea4c3e4f55d7408f2a5e74847aa8c8c3a713ae372d39813a5f13191d3833`；ISO `4b39f53875ce032b4b484980e83c487d10563bce0685ff1de252826919be6b67`。
