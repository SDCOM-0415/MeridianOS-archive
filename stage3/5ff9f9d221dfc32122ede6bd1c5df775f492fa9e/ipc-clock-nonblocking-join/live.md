# 已推整合树：时钟工作线程的双固件回归

2026-12-25 UTC。主仓 `5ff9f9d221dfc32122ede6bd1c5df775f492fa9e`，树 `1dd5eeb82714142e0970f0a1389e920c598bdb0f`，父提交 `95e2c7e3a42e37237f3b086d55a433382d046d90`。固定 Rust 1.85.1、Clang/LLD 19.1.7 与仓库工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。真实 C/Rust 的宿主回归和零截止边界夹具在整合树上各跑策略开/关，全部退出 0。不累计早先同一夹具的结果。

三个独立干净检出分别执行 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] all check iso usb`：默认、`IPC_CLOCK_QUERY=1`、再加 `SERVICE_RETRY_POLICY=1`。均通过，Live PE 分别为 1,019,392 / 1,030,144 / 1,027,584 B；硬上限 1,031,680 B。

QEMU：q35 TCG、单核、256 MiB，无网，无数据盘。只读 IDE 光盘 SHA-256 `3344a848667b64d853fd33f43964655972e053873d14cf6285424ea9341e58b5`（双开选项 ISO）。05:34:56–05:35:07 UTC，SeaBIOS、OVMF 各启一次，退出 0；光盘写字节、写操作和 flush 均为 0。OVMF 使用只读固件与临时变量。QMP 验证只读和光盘统计，串口命令后以 `screendump` 记录两个 PNG，再 `shutdown`。QEMU 共用参数如下，各固件另接串口及适当固件参数：

```sh
qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none \
  -display none -monitor none -S -qmp stdio -boot strict=on \
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=MeridianOS-x86_64.iso \
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
```

两条固件链均确认 `begin → pending`、`cancel → cancelled`、本次重开取到实际 worker reply，再查询为 `idle`；另一次取消仅收取一次，不返还旧值。SeaBIOS 回执 890013426 ns，OVMF 840012671 ns，两者为各次运行日志，不作为精度或性能对照。[SeaBIOS](seabios.png) / [OVMF](ovmf.png)。

仅内核可信 IPC。没有普通进程的启动、授权、等待、IPC，或根卷与持久账户验收。客机没有触发上一批 EventSet 的极端保护深度，后者仍只由其本批宿主夹具验证。

## 全量日志仅保留摘要

```text
PAIRED=1 SERVICE_RETRY_POLICY=0 opt=2
PAIRED=1 SERVICE_RETRY_POLICY=1 opt=s
run_exit=0
NEW=1 SERVICE_RETRY_POLICY=0 opt=2
NEW=1 SERVICE_RETRY_POLICY=1 opt=s
run_exit=0
0753e4741c7c9d2a610fbe7e940f36057c1a5160edc39e99bbed8856b4897b7f  default.log
16344ccca171dabc3b84bdde8cd6843f07da0e4a54ad84c29ff6924eccf20c85  clock.log
27ffa2be5f60c4e1fc03d805aecb9f9a111892f0f50ef6afebe82a5b4e1d8824  both.log
1e82b83d753f027614850bee1183e3e5a4b42e07e28260a0b4599af97f607bc7  route/run.log
6a26526f2f003165cb45c5de32a9e0f256bf1ff32b303040a5a9e57fdfddf6c6  join/run.log
d6022d8af271589bb245aa194c312be0e258d73732a1d528c2547e03d2fcbb88  preflight.log
9b322a839e7fe45254f4ea048da39a1a42abdae646a0ed6d5413bf46c46f2d2b  guest.log
cbb24e14dc8bbaae8512c3216f6e8f9e98161312bb22de580d27848496cb6498  live-evidence/bios/serial.log
a24e3f566df6cc52df893ca25adcfde7429862a975f87ad4ae46e5dd2b4b35b9  live-evidence/uefi/serial.log
9655703b18e851887c31d713d3061b058d9ffbf8aef54de45fc45a874dd820b9  seabios.png
2291d37e3a3d7a316e8d69239c80a3c3c2a8b9b4a17f224c394c819bc30f74d6  ovmf.png
```
