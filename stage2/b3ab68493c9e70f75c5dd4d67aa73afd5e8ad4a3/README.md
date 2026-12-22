# Shell 通配符和安全递归删除验收

- 日期：2026-12-22（UTC+08:00）
- 主仓：`b3ab68493c9e70f75c5dd4d67aa73afd5e8ad4a3`
- 工具快照：`0d06084e6aa7020f2326897006c4d8359c4ba1a0`（Makefile 固定提交和逐文件 SHA-256）
- 环境：独立 Linux x86-64 容器，QEMU 10.0.13、TCG，SeaBIOS/OVMF，Clang/LLD 19、Rust 1.85.1。仅使用临时 128 MiB SATA 虚拟盘、虚拟 ISO 和既有 Virtio 测试盘。未触发日常 CI，未发布或推标签。

```sh
make -j4 all check iso
make -j2 smoke
TOOLS=build/meridian-tools/0d06084e6aa7020f2326897006c4d8359c4ba1a0
python -B test_shell_delete.py --build build --tools "$TOOLS" --out /tmp/delete-bios \
  --firmware bios --input ps2 --language en --case blank --size 128
python -B test_shell_delete.py --build build --tools "$TOOLS" --out /tmp/delete-uefi \
  --firmware uefi --input serial --language en --case blank --size 128
python -B test_shell_locale.py --build build --tools "$TOOLS" --out /tmp/delete-locale \
  --firmware bios --input serial --language en --case blank --size 128
```

## 结果与范围

- 干净构建、宿主断言、23 项 Python 测试和 `make smoke` 双固件通过。保留原有冷启动/复位、PS/2/串口、TTY 行编辑、Virtio 往返等检查；末尾 #UD 是原有故障隔离用例。
- Live RAMFS 和安装后 FAT32 DATA 均验证嵌套目录的星号和问号、无匹配提示、非空目录需要 `-r`、`-f` 忽略不存在的目标、递归只删匹配项、无关文件内容保持不变。
- 实际根目录及其别名主动拒绝；`rm -rf /*` 会列出 DATA 目标，两步的默认项都是取消。实测各阶段取消不删数据；切换 VT 撤销待确认操作，另一个 TTY 工作目录不受影响。单独选中受保护的 `/SYSTEM` 测试目录并两次确认后才删除。
- 额外宿主验证：通配符 31 项结果测试与 4 项非法调用；真实 RAMFS/FAT32 提供者的 124 次操作，包括其他 TTY 正在使用的目录、FAT 交叉链接、镜像不一致及删除入口刷新失败保护。
- 验证过程中发现并修正了测试夹具问题：预期清单遗漏安装后保留的文件、QMP 的物理斜杠应使用 `slash`、后续测试应保留 TTY2 已进入的 `/WORK`、C 宿主夹具需要 TTY 键定义。初次尝试日志随附，未将夹具错误当作系统故障。
- 本次未覆盖 VMware/真机或 LFN，FAT32 原有 8.3 范围不变。实际操作不承诺 I/O 错误时跨多个目标回滚。

页面上的 PNG 为实际 QEMU 画面；测试脚本、串口/QMP 日志与其余截图在 `evidence.tar.gz`。

补充：已安装系统保存语言时输出「已保存语言」，旧夹具尾段误等「已切换至」，因此那两次完整脚本在已通过 RAMFS、FAT32 与目录提示符核心断言后报超时。归档保留其原始运行日志。语言用例改为独立读取 `env` 验证，并实测简中两步确认与繁中根目录保护；独立测试通过。
