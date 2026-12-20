# 长时压力测试

`tty_stress.py` 依赖主仓中同一版本的 `scripts/qemu.py`、测试盘生成器和构建产物。阶段 2 验收使用主仓 `803b03ef68b6c8038f16c345fc2472c59e22846b`，QEMU q35 / TCG。修改脚本后先核对模块接口与所验收的源码 SHA。

在主仓对应提交的干净检出目录执行（将 `ARCHIVE` 指向本仓克隆目录）：

```sh
make -j4 all check
make smoke
PYTHONPATH="$PWD/scripts" python3 "$ARCHIVE/stress/tty_stress.py" --firmware uefi --seconds 180
PYTHONPATH="$PWD/scripts" python3 "$ARCHIVE/stress/tty_stress.py" --firmware bios --seconds 180
```

迁移后的主仓不再有 `$PWD/scripts`；上述两个压力命令中的 `PYTHONPATH` 改为 `"$(make -s tools-dir)/scripts"` 即可取用对应主仓锁定的工具。历史验收若检出原 SHA 仍用原命令。

保留 Python 断言。压力测试使用私有串口 FIFO 和构建生成的测试盘副本，不联网、不挂载真实磁盘。输出位于主仓的 `build/tty-stress-*`；请仅将验收证据提交至本存档仓。
