# 整合树：维护命令 sched 双固件回归

2026-12-25 UTC。主仓 `21970637257cf96772d92217b8100ca12a9bb355`，树 `7a14e842a1c6096f2080e531b13b82685eca54b6`，父提交 `1a539838c3fcde16e4cd054a442de531a982df00`。

- 宿主先误传夹具参数 `pair`，夹具在执行产品动作前断言（需要 `fixed`），不算通过。改正启动参数后，GCC 与 Clang、默认及 TTY 预算两档均独立通过：每档 1,478 次拒绝与重建、130 次成功、9,015 次切换，末行 `PAIR_HOST_PASS`。
- 使用固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，UTC/C 环境；分别从干净检出执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，紧凑组加 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1`。两组通过，Live PE 1,018,880 / 1,031,168 B，后者离上限还有 512 B。
- 05:39:31–41 UTC，SeaBIOS、OVMF 各一次，q35 TCG / 单核 / 256 MiB，无网络或数据盘，只读 Live ISO SHA-256 `4cd45d98d9e644147b12ae742bf1314bb032b5c0a499671f6e9bb33e108c0864`。OVMF 使用只读固件与临时变量。命令序列为 `version`、`ps`、`sched`、`ps`、`sched`、`ps`、QMP `screendump`、`shutdown`，两台均退出 0，光盘无写入或 flush。

```sh
qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none \
  -display none -monitor none -S -qmp stdio -boot strict=on \
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=MeridianOS-x86_64.iso \
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
```

两固件每次执行均得到 `SCHED trace=ABABAB reclaimed=2 idle=1 ticks=2`、`SCHED demo PASS`。`ps` 显示累计回收 0→2→4，每次完成后只见控制台和 idle，无 A/B 留存。截图：[SeaBIOS](seabios.png) / [OVMF](ovmf.png)。低资源拒绝由宿主测试覆盖，客机仅正常回归，不能代替普通进程抢占、等待或 IPC。

## 全量日志仅保留摘要

```text
7ef9cdc24cb08dbea287313c55929badb35a03baa5e0932c94073db0ab4fe3c2  gcc.log
668b30e9e500ca0f90f99b9fe3c676c51d7177c55968bc22d9979c2c69344806  gcc-retry.log
93733e5aa0f9cb1cde30b337d39688fe76565d219cab9bd92e7bb3473e037af3  clang-retry.log
888da43da2606a21388ef8eaa54d4664b7ffa4eb0568e060d612d905c492e048  default.log
476ba0f409db9aee4306f5a2f8015e6c7c035274832f7e5731bf97afd0646fbc  tight.log
3c2578af1970f6da06758887a39501240c51b3f550d5f104e38d34fa2a1d25e9  preflight.log
ae999c20041ca9a71f693c3838b1abada879927130be2fd5b78c107734c69fd9  guest.log
914831a06df1d38571daa7b33ad6839ebc352d3c4cec5387ed7ebb0c24d91131  live-evidence/bios/serial.log
978856615a42e89867f69d413b1d066f7b57a2c8e485093002e020d50e748017  live-evidence/uefi/serial.log
57393a5ff222a02aa62add98a7d6f41653f8a36eb1e6d5a0d6923d96de397630  seabios.png
77a0157294871f1d0df0208c06cc652296e88cfbbabaadb5a7625e0539d2b558  ovmf.png
```
