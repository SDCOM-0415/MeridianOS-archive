# 3A-2：受限用户缓冲区拷贝

2026-12-23（UTC+08），测试提交 `ccb823af87c2c5fc6768745fced760d84aea24b0`、树 `bd80fd5a00d1f6dcc4280360a815487e9739467b`、本地父 `ec08b6acdc0fbfbaafd2b648d9c80f6d37c65527`。正式归档按主仓最终 SHA；源码文件指纹见 `build/changed.sha256`。未提交任何测试到主仓，未推送、运行远端 CI、打 tag 或发版。

**范围**：仅可信内核线程在内核页表根下访问指定未激活地址空间。按值输入/输出最多 256 B，核对所有者与代次、当前根、物理帧类型和页权限；先完成全范围预检，读失败返回零长度和全零缓冲，写失败不改任何用户页。零长度检查上下文和空间，但不解释 VA。尚未实现系统调用中的用户指针、公开 syscall、共享页、用户 IPC 或任意 ELF 执行。没有 QEMU KVM、SMP、真机、ISO 启动/安装或 USB 启动验收。

- 环境：x86-64 容器、QEMU 10.0.13、Q35 TCG 单核、256 MiB；SeaBIOS/VBE 1024×768、OVMF/GOP 1280×800。Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03。QEMU 不挂载真实宿主磁盘、不启用网络。工具缓存按 Makefile 固定 GitHub Raw SHA 和逐文件校验；固件指纹见 `build/tools.log`。
- 从干净检出构建默认和 `EARLY_RUN=1`，各自运行 `make all check iso live-usb` 与双固件 `make smoke`。默认仍不执行 Ring 3；两个配置使用相同的只读样本。原来的双 VT、串口键盘和调度路径回归不变。
- 外置宿主 C 夹具链接真实 Rust 模块和真实内存分配器，C 开启 ASan/UBSan（Rust 未插桩，LSan 关闭）。遍历 64 次完整的 4 组断言：边界长度 0、256、257，地址溢出、用户窗口外、空洞、两侧保护页、跨页读写、零尾、RX 只读、后半页不合法时前半页未改且失败输出全零、错误所有者、读写方向、旧代次、活动内核根不符、撤销与复用后原数据不可读。前后页数不漂移。真实来宾用相同断言及 IRQ 禁用上下文拒绝替代宿主的内核根模拟。
- 生产 `EARLY_RUN=1` 的同一内置样本，在 SeaBIOS 和 OVMF 各执行两次：两个映射同一用户栈虚址，内核传入不同的 4 字节内联输入，样本在 CPL3 写回位于两个栈页的结果，退出后内核在自己的页表下读回复核。均有两条 `EARLY-COPY … two-page mailbox verified`、两个不同 CR3 根、原 `exit=42`、两次回收和维护 TTY。未修改原来的退出闸门。
- 另在受测提交的临时夹具工作树加两个 C 文件，以及在原样本跑完后调用夹具；两个固件验证同样的生产往返、4 组安全边界及真实页数与 CR3 恢复。未修改任何陷阱/异常代码，负例仅调用边界检查 API，不执行畸形样本。日志和截图见 `guest/`。QMP 原始 PPM 经无损转换为 PNG，代表图为双固件 `*-probe-boot.png`；它们同时显示两个 CPL3 样本和内核边界测试。
- 截图共 36 张：默认与运行开启的双链 smoke 共 28 张，正式样本和夹具两固件各 2 张，共 8 张。smoke 内的 #UD 是项目既有预期诊断；其他测试失败或工具前置问题如出现则保留在 `build/`、`host/`、`guest/`。

## 复现

源树旁准备空输出目录 OUT，另准备同一 SHA 的无改动工作树 PROBE，及项目已下载的工具缓存 CACHE。设 E 为解包后的证据目录，以下从干净源码根目录执行：

```sh
bash "$E/tools/build.sh" "$OUT" "$PROBE" "$CACHE"
python3 -B "$E/tools/review.py" "$PROBE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" build/run run
  python3 -B "$E/tools/guest.py" "$OUT/guest" "$fw" "$PROBE/build" probe
done
```

可在本解包目录执行 `sha256sum -c CONTENTS.sha256` 与 `python3 -B tools/audit.py` 离线核复。本包不保存宿主私有路径、内存转储或任何真实磁盘。
