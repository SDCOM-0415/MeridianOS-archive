# v0.2.3 VMware Live 启动回归

2026-12-28，主仓 KSL-SERVER/MeridianOS 提交 25cc72337809b9977805554a154dbd7f94f65f14。仅记录发布及 VMware 冒烟，不变更阶段验收。

## 构建及介质

[GitHub Actions 52321847389](https://github.com/KSL-SERVER/MeridianOS/actions/runs/52321847389) 的 Ubuntu 构建、check、QEMU 双链 smoke、ISO 打包及 GitHub/CNB 发布通过，见 watch.log。CI 加速方式未独立核实。命令为 make tools，随后用 VERSION=v0.2.3 CLANG=clang-18 CLANGXX=clang++-18 LLD_LINK=lld-link-18 分别执行 make -j2 all check、make smoke、make iso。
首次查询时尚未发布，等流水线成功后执行 gh release download v0.2.3、shasum -a 256 -c SHA256SUMS，Windows 再用 Get-FileHash 核对，均一致。

## 测试与结果

Windows VMware Workstation 17.6.4 build 24832109，VMware 日志显示 WHP。预建 other-64，2 vCPU，4096 MiB，SATA 10 GiB，IDE 光驱。关机备份配置，临时挂载本目录 ISO，COM1 命名管道，COM2 文件。分别以 Legacy BIOS、UEFI（独立临时 NVRAM，关闭 Secure Boot）执行 vmrun -T ws start <vmx> nogui，经 COM1 输入命令。两条启动链均通过。

- BIOS 见 boot-serial.log、commands.log、bios-debug.log。version、uname、uptime 后 disk 进入菜单。后续输入的回车进入受保护分区详情并返回，Ctrl+C 退出，再执行 df、tty、help、version。看到 MBR 和两个受保护 FAT32 分区，未执行写盘操作。COM2 包含先前尝试的启动片段。
- UEFI 见 efi-serial.log、efi-debug.log。version、uname、uptime、df、tty、help 均有响应。
- 两次均到达 v0.2.3 TTY1，内存自检通过，识别 VMware Virtual SATA Hard Drive 10240 MiB，使用 RAMFS。shutdown 后 vmrun -T ws list 均为空，见 power.log。恢复 VMX 和 NVRAM 并与备份比对一致。

## 失败与边界

首次临时管道路径转义错误，VMware 报错断开串口。改正路径并保持 SSH 会话后成功。vmrun -T ws captureScreen <vmx> boot.png 因要求来宾登录失败，无截图。Windows 保留设备名使常规 COM 日志读取失败，通过完整路径重新提取。见 power.log。未验证屏幕实际绘制、物理键盘、安装、升级、磁盘写入、硬盘启动或真机。

两条链均未发现兼容 MADT，回退 PIC，PCI 使用传统配置，无 IOMMU 隔离，RNG 无可信种子。COM2 的 MODULE unavailable id=6 status=-7 对应 FAT32 初始化未成功，符合 Live 不自动挂载 DATA 的行为，不能据此判断持久卷读写。
