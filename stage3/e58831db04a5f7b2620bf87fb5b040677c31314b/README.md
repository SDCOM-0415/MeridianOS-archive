# Meridian OS 3A-4：独立作用域 SDK Rust FFI

- 日期：2026-12-23 UTC。容器 x86-64，QEMU 10.0.13 TCG，SeaBIOS/OVMF；Clang/LLD 19.1.7，Rust 1.85.1。
- 测试提交 b43ca43918dfab688fb140a07cdfbbf2562a120b，树 90b7425b53f6627d855f0813ea4f5d3ff6e9cd6a，正式父 4df02918b1611c0655e16a98779df1d57d2a52b0。
- 在干净构建目录运行 make -j4 all check iso usb。校验 ISO 普通 EFI、El Torito EFI、USB EFI，以及两种 BIOS Live 提取出来的 PE 均等于实际链接的 Live PE；默认不生成 SDK scope。普通 PE 476,672 B，Live PE 1,018,880 B，固定上限 1,031,680 B（余 12,800 B）。
- 同一干净构建上顺序 make QEMU_ACCEL=tcg smoke-bios 和 smoke-uefi（即 make smoke 的两个原版目标）。PNG 从 QMP 实际 PPM 无损转换、重新打开比对像素；来宾仅作正常内核回归，未运行 scope 或任何新程序。
- 在源根用已安装的固定 Clang/LLD、宿主 Rust 和已验的单独 Rust 1.85.1 x86_64-unknown-none sysroot 执行 bash 外置 tools/host-check.sh <evidence-dir> <isolated-rustc>。其两个 A/B 目录各自首次构建 SDK、复制交付目录、删除构建输出，之后分别链接 C++ 例与直接提取自 SDK 文档的 Rust 例。两者均只有一个现存 C ABI 实现、无未定义符号、无 Linux/宿主库、无入口/加载段，且各自产物两次字节一致。
- 23 个布局/常量值（包括两个 C struct 的大小、对齐及全部成员偏移）逐字节比对 C 和 Rust 输出。宿主合成回调覆盖最大计划、初始化失败、工作失败、清理失败、尾项无效计划无回调、空参数与上限；检查精确逆序与主/清理错误。父版 C 头与归档逐字节相同，未新增默认 make/sdk/sdk-dist 依赖。
- 首次宿主/裸链接、原版构建均通过。保留初次全部输出（Rust 空计划文档示例只使用部分全量绑定，出现无害 dead_code 警告）。未验证真实硬件、Meridian 来宾程序、Rust CRT、跨语言动态运行时；无程序入口、系统调用或启动链变化。
