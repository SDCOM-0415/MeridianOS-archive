# 一次性账户来宾窗口：未通过登录

- 2026-12-27 CST；基准主仓 934a5262b2af7aa987b95911e33f95a2539992c4，实际候选同 [上一轮](RECURRING-CLOCK.md) 的未合入 `f184a0113af8bff6eea519d9bd13e7d074d0ce99`，复用同一 ISO/合成只读盘，经哈希复核。隔离 Linux 容器、独占 q35 QEMU TCG、禁用网络；Legacy 执行慢速/常速两个输入计划，UEFI 执行常速计划。只有看到全部服务 READY 与正确的前置画面才允许一次性合成测试账户输入，不测试密码猜测或重试。
- **Legacy 两轮都没有进入登录**，输入请求数为 0。慢速计划卡在 mount 首次 READY 发送第二阶段超时（mount 首轮 bind/read/send/init `81 81 82 53`，init reason 257 code 9）。常速计划两存储服务均完成首次 READY；随后 mount 的循环 `cycle 9 activity 196`，程序在后续完整读取并执行零期限停止轮询后，已有的 TICKS 报告达到原绝对期限。窗口内选中宿主机外的其他服务控制操作和新角色借用启动；位图只表示选中，不证明其耗时。mount 退出码 6 的观测先于 logind READY 接收拒绝，不说明 logind 从未调度。
- **UEFI 三服务 READY 后到达 Name 和 Password 提示。** 通过固定私有驱动送入一次合成输入；只核对已安排按键请求总数，不记录按键内容。未看到合法 Shell 画面；init `reason=258 code=0` 后停止。当前证据不能区分保护终端收尾、批准兑换、会话建立或进程启动失败；不得宣称凭据验证成功。
- 仅一张在输入前抓取的 [空白 Password 提示](UEFI-PASSWORD-PROMPT.png)。三轮都未达到结束阶段的设备写入统计，实际只挂只读合成盘，未验证文件写入或跨重启。本试验不动路线图。
- 完整日志只留 SHA256：助手窗口 `c0abc83e908c9d7861a4f34a56818f3d902fac35e9fc47561f2e80132180fbc4`；Legacy 慢速串口 `79acf68d5854cd082568f4683909bc428e7df80fd0c60dbbfc1192af998a7306`；Legacy 常速串口 `8356d3476db839b18454a3500f8aba7b74b3e0c1b87aebbc36302645206cd8d6`；UEFI 串口 `3c9b2bf1e45506a692eecf689a6f7b40702ac620ad7cd68e6314d64ee2f13e41`；ISO `ae460bacd3f6a3d82db711e9389959f07f78ee65e4ce1aedd3e9d30c03f757a1`。

输入前 PNG 的 SHA256：`d7bcd8567679b371924b8c936559174749535c6760d8c99a96f509798c34039e`。
