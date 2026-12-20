# Meridian OS 构建与测试工具

本目录与同级 `tests/` 从主仓 `SDCOM-0415/MeridianOS` 的 `24768cc03e9693745d4c164af8ffc30b320ed6ab` 迁入，沿用 [Apache-2.0](../LICENSE)。主仓维护内核和构建入口，存档仓维护脚本与测试。更新这些工具时，先发布存档仓的新版本，再更新主仓 Makefile 中的完整提交 SHA 与文件校验清单。标签用于记录版本，不参与 raw 下载。

| 路径 | 作用 |
| --- | --- |
| `scripts/bios_image.py` | 从共用 EFI 内核、MBR 和二阶段引导器生成 Legacy BIOS 裸镜像 |
| `scripts/qemu.py` | 跑 UEFI 或 SeaBIOS，处理 KVM/TCG 探测、冒烟测试及证据输出 |
| `scripts/virtio_test_image.py` | 生成只供验证的临时块设备镜像 |
| `tests/` | 需配套主仓内核源码的宿主 C 单测，以及 Python 单测 |

在对应的主仓检出目录运行 `make all check` 和 `make smoke`。主仓从 GitHub raw 自动取用锁定版本的工具，不需要在主仓保留副本或把文件手工复制进去。也可用 Python 单独运行脚本的 `--help` 或运行 `python3 -m unittest discover -s tests -p 'test_*.py'` 检查存档仓的纯 Python 用例。长时压力脚本单独见 [stress](../stress/README.md)。

构建工具不读取 `versions/`、`stage*/` 的二进制证据和 LFS 图片，不挂载真实磁盘。构建产物及其截图只提交到本存档仓。
