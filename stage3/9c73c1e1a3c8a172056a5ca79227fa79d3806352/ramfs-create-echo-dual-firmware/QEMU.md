# RAMFS 创建回执和 echo 重定向双固件实测

- 2026-12-28，主仓 main `9c73c1e1a3c8a172056a5ca79227fa79d3806352`（树 `3f555a122320fc3a28260e572876e532f547b8b9`），默认维护配置；不是用户最早独立测试的 v0.2.1 镜像。未为这次验收改代码。
- SeaBIOS VBE（1024×768）和 OVMF GOP（1280×800）各冷启动 1 次。QEMU 10.0.13，q35、1 vCPU、256 MiB、TCG（QMP 核验 KVM 未启用），无网络、仅临时镜像副本。使用存档固定版 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 qemu.py，向来宾发送 PS/2 键，断言真实 UART 逐命令输出；QMP 在发送回车成功后等待约 200 ms 请求帧缓冲截图。图片均未经裁切。
- 两个来宾均严格匹配下列输出（省略提示符、命令输入回显）：

| 命令 | UART 输出 |
| --- | --- |
| 首次 `touch a.txt` | `File created in RAM.` 恰好一次 |
| 重复 `touch a.txt` | 无另行输出 |
| 首次 `cp a.txt b.txt` | `File created in RAM.` 恰好一次 |
| 重复 `cp a.txt b.txt` | 仅 `Destination exists.` |
| `echo hello > c.txt` | `Saved to RAMFS.` |
| `cat c.txt` | `hello` |
| `echo world >> c.txt` | `Saved to RAMFS.` |
| `cat c.txt` | `hello`、`world` 各一行 |
| `echo on` / `echo -- on` / `echo visible` | 分别为 `ECHO on` / `on` / `visible` |

截图：[SeaBIOS touch](bios-touch.png)、[SeaBIOS cp](bios-copy.png)、[OVMF touch](uefi-touch.png)、[OVMF cp](uefi-copy.png)。每张均可见命令和新建回执。

执行前一次外壳路径查找错误，未调用 QEMU。第一次 QEMU 启动因未加载本地 libcapstone 在握手前退出，无来宾执行。补足运行库后，SeaBIOS 首轮观察到重定向 `Saved to RAMFS.`，测试脚本原误期望静默，故停止该轮。按产品契约修正测试预期，重新冷启动两种固件，全部通过。无新存档 PPM、磁盘镜像或原始日志。

范围：只验证默认维护入口的 RAMFS，不验证已安装普通用户 Shell，不证明 HOME 持久写、重启保留、账户或正式根上启动。路线图不新增勾选。

## SHA-256

主仓构建产物：`BOOTX64.EFI` 为 `3acc85d41161797e24a723f51cb35ffc89964ece48bcd4af24291c11c8505bfc`，`meridian-bios.img` 为 `b7fc7b92764e13da491d3d72875081703ad831e612dd8a2983471ca29b958aed`。全量日志只留以下摘要：

```text
035ce9bd232b0c3aace45cd42e0c866222bbd20dfe876ea8499e6b5e94451536  run.log
a61704e11eb3aab1bf6dad177520c306471ab036f153c244dbcf53ed859666f9  bios.serial.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  bios.kernel.log
ef6131da3cf8ec8f57f79f509bf6b9aad0d1e69a6c3f228c64dc9281c044dcfd  bios.qmp.log
90a26805b78f29898e5dc518c51f99fa48787adcb1f43ce76e095c2368dd0bc8  bios.stderr.log
5fdd3250779db81e9688de89c72ced2b399d82a3bf17cd2a8d633eee69c5c001  uefi.serial.log
60e961e5e8312891c59fbc68f77ca0b689e0f19ddec033bc83d7afd0f35deae8  uefi.kernel.log
5cc9b79864666f561b389d2f83ef877c39c7d2080da786562aef523a36c508a9  uefi.qmp.log
90a26805b78f29898e5dc518c51f99fa48787adcb1f43ce76e095c2368dd0bc8  uefi.stderr.log
45b79cf50f8b31440eb9481b56e9a9215073b3b5ac7582231e5cfd21a6edc584  start-failed.log
8a1ea0e38c51a775f2f1d00bcea999eb8b87e8ed81e8f5f0f823727766a09b67  start-failed.stderr.log
a2268a605f2f24401428dcfcce4c66d745228cbe4bfe08748ff6f76db65e52f5  pilot/run.log
7d7c4415336291021a097661f2b95809b4fb3f22b7c05c8b9c296187c48f6213  pilot/bios.serial.log
2e3a911fe6077edcce502c1595bc6c4747a298832f1dae3c566d7b765ddd5962  pilot/bios.qmp.log
dd8dd9464ebfe5bc1c4d0d012a5c93f03255757d335d89501cfdb2ee402a34a2  pilot/bios.kernel.log
0aa5f1ccc52aee844db1a41c2ffa9376f8b8987a61a1b68e28314da49b629946  pilot/bios.stderr.log
```
