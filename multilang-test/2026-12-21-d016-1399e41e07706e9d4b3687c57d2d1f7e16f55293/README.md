# D-016 多语言工具链本地验收

- 日期：2026-12-21（UTC+08:00）。
- 主仓：SDCOM-0415/MeridianOS，完整 SHA `1399e41e07706e9d4b3687c57d2d1f7e16f55293`，源码树 `f2c4e2906cd32a6c9d5d35f7161dec8514a68ec7`。本地验证只读快照的树与发布提交完全一致。
- 环境：Dot Debian 13 x86-64 容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、QEMU 10.0.13；OVMF 和 SeaBIOS，均由测试脚本确认实际使用 TCG。本地无 /dev/kvm，未用 Codespaces，未进行真机或阶段 3 GUI 验收。
- 两个模块使用标量 v1 C ABI：Rust 负责 TTY 输入分类，C++ 负责 RGBX/BGRX 像素编码。C 持有队列状态、验证、裁剪及设备访问；汇编不变。

## 复跑

```sh
git checkout --detach 1399e41e07706e9d4b3687c57d2d1f7e16f55293
export CLANG=clang-19 CLANGXX=clang++-19 LLD_LINK=lld-link-19
rustc --version
rustup target list --installed
make clean
make -j4 all check
make smoke
```

QEMU 放在 PATH；用 4M OVMF 同版本 CODE/VARS，非标准安装时设置 OVMF_CODE 和 OVMF_VARS。不手工编辑归档工具，继续使用 Makefile 当前固定提交和逐文件校验。

## 本地结果

| 项目 | 结果 |
| --- | --- |
| 干净构建与 make check | 通过；5 个宿主 C 测试程序加 16 个 Python 测试。实际链接同源 C++ 像素及 Rust 行规程对象。 |
| UEFI | 通过冷启动与重启，1280×800 GOP；[TTY1](qemu-vt1.png)、[TTY2](qemu-vt2.png)。 |
| Legacy BIOS | 通过冷启动与重启，1024×768 VBE；[TTY1](qemu-bios-vt1.png)、[TTY2](qemu-bios-vt2.png)。 |
| 双启动回归 | 两条链均检查内存、键盘、PIT、线程调度、受控 virtio 往返与恢复、两个 VT、行编辑/回显/Ctrl+C/原始模式、诊断异常。两套 VT 恢复画面分别逐像素一致。 |
| ABI 与链接 | 两个新 COFF 对象无未定义符号，反汇编无 SIMD 寄存器指令；Rust 第 5/6 个形参使用 Win64 栈槽。最终 EFI PE 导入目录为空，无 CRT 动态依赖。 |

见 [干净构建与冒烟日志](build-check-smoke.log)、[ABI 检查](abi-inspection.log)、[UEFI 串口](qemu-serial.log)、[Legacy BIOS 串口](qemu-bios-serial.log)。截图是 QEMU QMP 的实际 PPM 导出无损转换成 PNG。

### 未通过的尝试

- 首次编译因 `forbid(unsafe_code)` 也禁止手动导出符号而失败；仅为版本化 ABI 符号标注并局部允许，模块其余代码维持 `deny(unsafe_code)`。见 [编译器错误](attempt1-build.log)。
- 第二次构建与单测已完成，但给 Make 注入 QEMU 环境变量与旧 Makefile 同名变量冲突，未启动虚拟机。把包装器放入 PATH、清掉这个环境变量后重跑。见 [冒烟启动错误](attempt2-qemu-override.log)。

## GitHub Actions

[Build and boot x86-64 #50650129753](https://github.com/SDCOM-0415/MeridianOS/actions/runs/50650129753) 通过：Ubuntu 24.04 安装 Clang/LLD 18 与固定 Rust/UEFI 目标，检出后下载并校验工具，完成构建、单测及双启动 smoke；原始 CI 产物保留在该运行记录。
