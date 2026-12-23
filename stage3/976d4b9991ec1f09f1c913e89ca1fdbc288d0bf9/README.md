# Meridian OS 3A-4：独立调用方缓冲区 arena

源码、树、精确正式父见 source.txt。日期见 build/environment.log（UTC）；x86-64 容器内 Clang/LLD 19.1.7、Rust 1.85.1，使用已单独安装官方 x86_64-unknown-none 组件的 Rust 副本，不改变默认工具和内核；QEMU 10.0.13 TCG。

- 在精确源码根运行 bash tools/host-check.sh <证据目录> <隔离 Rust 编译器绝对路径>。A、B 各从干净目录构建 sdk-arena，复制交付布局后删原输出。C/C++/Rust 都仅由复制目录链接同一归档（C++/Rust 实际宿主运行），C 与 Rust 的 15 项类型/常量布局相同。C 测非自然对齐基地址、页对齐、不改失败数据/元数据、缓冲满、SIZE_MAX 请求、元数据重叠拒绝、重置后新分配使用相同区域但不是旧句柄，32,768 项模型比较；实际 C 同源代码 ASan/UBSan 另通过。
- 验证三语言裸 x86-64 SysV 调用方，Rust 从配套说明直接提取 no_std 示例。每种两个独立构建均为 ELF ET_REL 且字节相同，无宿主库引用、程序入口、动态段或未定义符号。ET_REL 未被装载或执行。
- tools/build.sh <构建目录> <仓库固定校验工具缓存> 运行干净 all/check/iso/usb。默认未生成或链接 arena，sdk、sdk-dist、sdk-scope 对正式父字节相同。默认与精确父普通 PE 均 477,696 B，Live PE 均 1,020,928 B，距未修改的原上限 10,752 B。唯一跨构建 PE 差异是 CodeView 标识和随之变化的嵌入校验和。实际 ISO/USB 五路内嵌 EFI/BIOS Live PE 匹配对应链接产物。
- 对同一默认构建串行 make BUILD=<构建目录> QEMU_ACCEL=tcg smoke-bios、smoke-uefi；仅检验原版来宾内核，没有在 Meridian 用户态运行 SDK。实图由原版 QMP PPM 无损转换，tools/capture-stock.sh 可重复转换。
- 首次宿主、裸链接、默认构建均成功；第一次起草 BUILD 引用触发 Python 的无效转义警告，冻结源码前移除，未进入测试版本。首次构建日志中的 Rust dead_code 警告只因文档用例没有引用完整接口，不影响链接，保留原始日志。未验证真机、完整运行时或内核 ABI。

精确默认 SeaBIOS 与 OVMF 原版冒烟均通过，共验收 14 张真实屏幕（每固件 7 张），无失败的 QEMU 轮次。
