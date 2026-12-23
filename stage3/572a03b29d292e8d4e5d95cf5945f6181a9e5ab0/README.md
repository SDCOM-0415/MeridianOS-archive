# Meridian OS：维护 TTY 历史的恢复复验

**源已无损恢复，原证据包未恢复。** 新本地提交为 6c166525baa11fbe1717e809804d955320f45614，父提交是从既已发布主仓恢复的 3b3e6806f8805040dec39c4fe2538a6dd4b66b26。新旧候选的 Git 树，精确相同为 8284abef91692653cf28cd3cf28bd4db3f5d2597（旧本地历史候选提交 0c6d8630700c9e8383a92921fe184913c9a56a6d）。本包只包含 2026-12-23 UTC 重连之后的新验证，不假称恢复了丢失的原截图、首轮失败文件、工具工作目录或原提交对象；源补丁已独立保全，并记录其 SHA。

- 维护 TTY 历史在启用 Shell 工具时维持每 VT 独立，12 扩到 32；浏览在最旧边界停住，越过最新项的 Down 恢复草稿和原插入位置。记录器仅接收完整、可重放的 ASCII 命令；盲输入、环境变量赋值（含非法赋值）、文件编辑本文不记入历史。不新增 Tab 行为、PTY、用户态 Shell、按用户历史、存盘、程序执行或公开 ABI。
- 静态两 VT 的 COFF .bss 合计增量 5120 字节，SHELL_TOOLS=0 不变。tools/layout.py 用当前构建器以相同参数单独编译父/候选的关键翻译单元，报告单个函数栈帧而非累积最大调用深度。双固件依旧报告 65536 字节引导栈。
- 新环境从已配置并经 APT 签名验证的 Debian 固定快照下载/解包工具，没有安装到系统。Rust 由系统发行版的 rustup 从 Rust 官方发行端恢复项目固定 1.85.1 和 x86_64-unknown-uefi。clang/LLD 19.1.7，NASM 2.16.03，QEMU 10.0.13，匹配 OVMF 4M 与 SeaBIOS。QEMU 通过 -L 指定独立解包目录，Q35 TCG、256 MiB、单 CPU、无网络；缓存使用已保全、由 Make 验证的 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da。见 build/tools.log 和 tool-provenance/。
- 原版 make smoke 含可恢复 Virtio 测试盘的写读还原和原有 #UD 负控；Live 专项的只读 El Torito 光盘和可写一次性测试盘均核查零 OS 磁盘写入/flush，整盘哈希前后一致。裁剪验证另用标准 BIOS/UEFI 启动介质。OVMF 私有固件变量文件不计为 OS 磁盘。
- 真实 PS/2、COM1、VBE/GOP；68 次提交两次绕环后保留最后 32 条，记录上下边界及两个 VT 草稿/光标切换的逐像素比对。还覆盖盲输入、赋值排除、UTF-8 限制和三语帮助。宿主 C ASan/UBSan 使用真实 TTY/Shell，Rust 链接对象不带插桩，LSan 不运行。不验证真机、KVM、USB、整体 3A 或持久/账户级历史。

## 复现

SOURCE 为干净恢复提交的检出，BASELINE 为 3b3e680 的干净检出（可只读），EVIDENCE 为解包目录，PINNED_CACHE 为事先已知完整快照的缓存。使用适配的 QEMU、OVMF、SeaBIOS、NASM、clang/LLD、Rust 工具链、xorriso、dosfstools、mtools、Python/Pillow。并行构建可用，QEMU 顺序运行。

```sh
cd SOURCE
bash EVIDENCE/tools/build.sh EVIDENCE PINNED_CACHE
python3 -B EVIDENCE/tools/glyphs.py > EVIDENCE/host/glyphs.log
bash EVIDENCE/tools/host.sh build EVIDENCE/host > EVIDENCE/host/run.log 2>&1
python3 -B EVIDENCE/tools/layout.py BASELINE . EVIDENCE > EVIDENCE/host/layout.log
bash EVIDENCE/tools/run-guests.sh EVIDENCE build
cd EVIDENCE
python3 -B tools/audit.py
sha256sum -c CONTENTS.sha256
```
