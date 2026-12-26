# 已安装链：PCI 配置访问缩减候选，双固件未通过 READY

- 时间：2026-12-27 CST；归属主仓已发布提交 e12076aa1645d625407218c8c9e57fd073c5c3a1；**临时候选未合入**。试验起点索引树 1f0e3655ff312b88d1731294334e82ddbcb305c5，加单文件 console.c 补丁后为 41929c9b4024d351d472ebc3f3e0e039fbb7ebbe。补丁 SHA256：e64acbbbf081da16617d0ad6c0d3d9c26b197c5e305e52d47418f9cbcf8aadae。
- 方法：使用仓库的 `make VERSION=dev REPRODUCIBLE=1 installed-root-programs live-resources installed-root-base installed-root-tool` 构建启用可选已安装角色的专用候选；`make VERSION=dev REPRODUCIBLE=1 installed-root-iso` 封装，预检校验只读 ISO、合成介质及驱动脚本哈希。独占 QEMU q35 TCG、无网络、只读合成盘；先后执行 Legacy 慢速、Legacy 常速、UEFI 常速。只在服务 READY 后才允许输入。未启用诊断标记。
- 宿主：GCC 14 UBSan、Clang 19 -Oz 各对原版与候选运行 6,000 组模拟端口场景；观察流逐字节相同（5,668,128 字节，SHA256 `0b256cf8d6b0bf20a31e89dd5467774fda3579638feca8db07ded6d057ad91d1`）。pc/q35 -Oz COFF 核对保留原有授权活查、8 次目标读取、CF8 恢复与旧路径，不新增中断屏蔽。宿主数据不等价于来宾时序。
- 来宾：**三次均未确认 deviced READY**，终止前串口关键段均为 `INSTALLED: init departed; reason=257 code=9; stopped`。未发起任何键盘输入；未验证普通登录、Shell、保存或跨重启；提前停止，无登录截图，也没有完成时的实际写入计数。没有源码合入或路线图勾选。
- 全量运行摘要 SHA256 `7fe3433236e80b74322d7eecd49196fd5a73302b31f4a087bac472e429a89d38`。Legacy 两轮串口 SHA256 均为 `856539981096e747eff1c3f0ee69992fc856f0fd8f553d4cc7e5064afd3d1ea1`；UEFI 串口 SHA256 `06f04b3645d78a5f424a15e8b77636b1c7c1d8c3d43dbb9efc912401746593e7`。ISO SHA256 `78be96af40592ea4f7e1a597cc097bc9bc9054a22748166ba0661b5bbdbbbe0b`。
- 判断：减少端口操作本身不足以恢复该组启动。先记录首次 READ/READY SEND 的具体退出阶段及 init 的接收结果，再决定是否保留优化；不改变既有截止期、权限与活查。
