# 部署卷校验和等价加速：没有解决来宾启动超时

- 时间 2026-12-27 CST，归属主仓 022139671e85c6507f9ddfd0aa221d17b143b178。实际未合入临时树 `676eace57d45d6d9e246e5009fe9a97101471b3d`；从挂载收尾候选 `d4c7d16d9b27305cc3992f5f984e546689a318c5` 加补丁（SHA256 `ab88e445d17978b69a6cc8ebda44c0e32ca2cd1241bfc3867e15d3db3856b574`）。只在部署模板使用现有 GPT CRC-32 与 ext4 CRC-32C 的编译期常量字节表，未改检查范围、存储读取顺序、信任或期限。只针对非密码学元数据一致性。
- 宿主 A/B 合成 ext4：实际 Mounted::sample 逐次比对读取顺序、传入校验字节、结果及 304 B 输出一致。逐读点失败单卷 113 / 双卷 209 例、元数据错误分别 6 / 8 例，原与候选都同样拒绝。各布局预热 12 对再交替 101 对，宿主 CPU 中位数单卷 3.237→2.520 ms，双卷 5.525→4.360 ms；不含固件、设备等待或真实调度。普通和 Live 的四对 COFF 对象逐字节相同。
- 真实双固件来宾：用 `make VERSION=dev REPRODUCIBLE=1 installed-root-programs live-resources installed-root-base installed-root-tool` 与独立目录 `make VERSION=dev REPRODUCIBLE=1 installed-root-iso` 完整构建。固定工具/媒体哈希验证后，独占 q35 QEMU TCG、离线仅合成只读盘，Legacy、UEFI 各一轮 ready-comparison，不发送输入。
- **两轮皆未全部 READY。** Legacy 的 mountd 首次读成功、READY 发送第二次核对超时（`81 81 82 53`）；UEFI 两存储服务首次 READY 已完成，mount 后续读结束时钟检查达到原截止（`cycle activity: 9 76`），登录服务 READY 未获确认。两轮 init 均 reason 257 code 9。未获得登录画面或结束时的写入计数，没有登录、运行命令和持久化验收。
- 全量日志 SHA256：运行 `42814d2f60fb2dfb3bde94bfd41fabfa24fe6608433d65aeea8fdcaab7c59d92`；Legacy 串口 `79acf68d5854cd082568f4683909bc428e7df80fd0c60dbbfc1192af998a7306`；UEFI 串口 `c2a3d5846dcb94877c8b41298a9f2ae3259510a855a3d63142a5d0b32d63814c`；ISO `08c171a570c0cd03617a3133a909f5115754bf18635289caaf27a8b413fa0534`。不据此合入启动修复，不勾选路线图。
