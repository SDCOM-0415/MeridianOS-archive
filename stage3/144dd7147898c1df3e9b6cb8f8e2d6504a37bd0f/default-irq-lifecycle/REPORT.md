# S3-DEV / S3-TIME：默认 IRQ 入口的宿主登记与退场核对

- 2026-12-28（UTC+8），主仓 `144dd7147898c1df3e9b6cb8f8e2d6504a37bd0f`，树 `ce3c8bef94458d854c8fc995f511dcf64210b063`。没有修改主仓，不勾路线图。宿主 Linux x86-64，Rust 1.85.1、GCC 14.2.0（UBSan）、Clang 19.1.7；无 QEMU、固件或真机运行、加速参数和屏幕证据。
- 在该干净源码树运行 `bash "$H/run.sh"`，H 为本目录绝对路径，PATH 使用上述工具链且 rustc 具备 x86_64-unknown-uefi 目标编译库。仅在宿主运行实际 `src/kernel/irq.rs` 的 C ABI 入口，定态 HAL 夹具模拟绑定与解绑返回，未运行真实控制器或 ISR，未完成内核 PE 链接。
- 默认入口的源码证据：`src/arch/x86_64/interrupts.c` 启动时为必需 PIT 与可用 PS/2 分别挂载独占顶半部，二者未绑定延后回调。实际 HAL 确认中断、调用登记表、发 EOI 后，再走 `os_scheduler_tick_v1`；默认控制台循环 `src/kernel/main.c` 中先 poll IRQ、再 poll timer，没有工作才通过 scheduler 等待一拍。PIT 饱和不回绕。默认 IRQ 回调不是时间截止检查替身；实际硬件/串口、IRQ 调度与截止的联合效果未测。
- 两档宿主输出均为 `PASS IRQ registry direct=1024 shared=3 deferred_work=2 mask_retry=1 binds=3 releases=3`。直接检查两个正常独占源各 512 次投递并保持 IRQ 屏蔽返回、无需延后回调；另用合法共享源验证重复待办合并、未处理待办时先不释放、正常运行的回调期间新通知保留下轮、最后句柄在控制器仍有待完成投递时保留原路由，待它可释放才正式退场。共享延后源仅夹具，不宣称默认 PIT/键盘使用此功能或测试了硬件的屏蔽行为。
- 生产 IRQ 模块在 Linux ELF 与 UEFI COFF 各 O2/Oz 独立编译通过，宿主运行退出 0。定时器适配及回收方向的源码核对未发现应改契约：关闭集合故意遮蔽旧唤醒、取消或超时，避免交付重用槽的数据；正常撤回已排队 one-shot 清槽，已派发回调也不能发布到退休 token；默认存在线程回收路径已保护原领取者。这些只是接线核对，没有再跑普通 D-028 WAIT/Fx 夹具。未找到新的可证实默认运行缺口，不提交诊断、重构或推测性修复。

## 原始日志 SHA-256

31386c7482af5848d8e87255ca69368aa3602b0dd80057bbb382ec1d6075accd  run.log

根代理在同一树复跑，退出 0，整日志 SHA256 与上值完全一致。
