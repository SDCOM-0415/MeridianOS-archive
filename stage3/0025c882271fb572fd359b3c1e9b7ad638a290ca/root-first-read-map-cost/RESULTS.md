# 根卷首读排查：23 次页表复核的独立双固件量级
2027-01-02 03:00–03:02（UTC+8）。主仓 `0025c882271fb572fd359b3c1e9b7ad638a290ca`，源码树 `955705028bd1162867a18e033a256dd461a5b6bc`；本批未修改主仓。证明范围：**隔离 QEMU 来宾的临时映射检查**，不是实际 mountd 首读、READY 或登录。

- 根卷首读在已绑定、仅 init 和 mountd 在场的常驻授权成功路径下，静态数出前/后 8/15 次完整映射复核。运行真实 staging `create/query/destroy`，每个 query 确实执行一次原 `Map::intact`，但不执行实际服务、调度交换或部署授权。从同版 init、mountd 的只读 ELF 构造两个临时页表（映像 3/2、栈各 4、表各 5 页）。成功时 23 帧悉数回收；旧句柄不能查询。详见[构建与固定输入](MAPQA.md)。
- **四次有效验收运行全过（各固件两次冷启动）**，每次 4,462 次定时映射查询，并回收 23/23 帧。无真实盘、根卷、凭据、保管方、Ring3 启动。只有只读合成 USB 引导介质：QMP 确认零写入、零 flush，前后 SHA-256 相同。无 ISO、CI、tag 或 Release。
- [独立宿主对照](host/RESULTS.md)：实际地址空间库及合成调度/页分配回调，两次直接 23 次组合的线程 CPU 中位 **59.958 与 64.328 µs**；合成错误角色、任务、根/页归属失败均拒绝并完成回收。它与 QEMU 不是同一种计时，不能相减或外推。

## 来宾 100 Hz PIT 实际计时
每个测量启动含一次单组诊断和三批各 32 组，分别直接测 8、15 或 23 次核验，批内不打日志。下表每格是三批的**实测总拍数**，不是单次分位或墙钟时间。粗折算用 3 批 96 组的 23 次一列平均乘约 10 ms；PIT 量化和云机抖动明显。

| 固件/运行 | 每批 32 组 × 8 | 每批 32 组 × 15 | 每批 32 组 × 23 | 23 次单组粗略均值 |
| --- | --- | --- | --- | --- |
| SeaBIOS 1 | 3/3/1 | 3/3/4 | 5/6/11 | 2.29 ms |
| SeaBIOS 2 | 1/1/1 | 2/3/2 | 3/3/4 | 1.04 ms |
| OVMF 1 | 2/1/1 | 2/1/1 | 3/4/3 | 1.04 ms |
| OVMF 2 | 1/1/1 | 2/2/6 | 5/4/3 | 1.25 ms |

这是全套 23 次核对隔离后的量级，不是单次上界。测量包含 query 的 guard、查找、完整扫描、返回布局及测试断言，实际部署的 slot 布局及授权、请求排队、VFS 介质采样不在内。带屏障的 TSC 仅供同一来宾内部对照，没有换算墙钟。此证据**不支持为了抢首读期限而减少完整页表检查**，也不能排除实际部署的其他前后置工作；不确认或修复历史超时根因。

## 复现与异常
- 依 [MAPQA.md](MAPQA.md) 生成同一份只读诊断 PE 与 BIOS raw。BIOS raw 的私有副本零填充至 128 MiB（原 1 MiB 逐字比对），EFI 放进独立 64 MiB FAT32 raw 的标准 `/EFI/BOOT/BOOTX64.EFI` 并读回 `cmp`。两盘分别 SHA-256 `22a007fa058aa34cde03c3e6dfe1b359a4a2ca69b2adeb1ddb6d018c2f25691b` / `2ee2ad2f218ab5c8defe6642b4c417101f6f77995b66fc1aa43df47a62258434`；均不上传。
- QEMU 10.0.13 q35/TCG，`-cpu max -smp 1 -m 256M -nic none -boot strict=on -drive if=none,id=boot,format=raw,readonly=on,file=BOOT -device qemu-xhci,id=xhci -device usb-storage,bus=xhci.0,drive=boot,removable=on,bootindex=1`。SeaBIOS 使用 `bios-256k.bin`；OVMF 使用只读 CODE 和每轮单独复制 VARS 的 pflash。通过 COM1/COM2 收日志，QMP 核对 TCG、只读、零写/flush、实际 PNG 与干净退出。第一组顺序 BIOS→UEFI，复验 UEFI→BIOS，均单独运行。
- 第一轮启动器正则缺 multiline，未识别已在 COM1 打印的 PASS，手动取消（退出 130）。该轮 BIOS 来宾已打印 12 条量级和 23 帧回收作参考，但不算有效验收运行，也没有截图。仅修正主机查找规则 `(?m)^MAPQA: PASS$`，未改来宾或介质，重新冷启动双固件并额外复验。 
- [SeaBIOS 截图](bios.png)、[OVMF 截图](uefi.png)。真机、VMware、完整部署、实际首 READ、READY 和登录均未验证。

## 全量日志摘要
```text
eee13aa831d59187b5796f162f927c51d5307334acb5d47a6a34027ebc7f1827  verified.log
3bf38c87a4d636cfc23c3a095dffe431500d443eb115c3597207ef48656ead18  repeat.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  initial-launch.log
f4d391ff469658721d2eadddf116fdfd5c48b23d5fdf5f5d6deac8d6e5e5ad2a  bios-exact/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-exact/kernel.log
d9b704b6590bcba0131e6497b5e587465dd74e888a2ab8869f92f753ebfd3ef9  bios-exact/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-exact/stderr.log
70d971b319aaaaf942d55fddb8384c44ffda6f1db1f41cc3e82ab5c88b9d7619  bios-verified/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-verified/kernel.log
816eeba531438238ca88c0ea4eddbf5c1126f55123a029dfe81552ed756b8817  bios-verified/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-verified/stderr.log
6e165be1b95dc5ae510ed3778d8b803162ff2c039bf55152d0bf6a0f6330ddbc  bios-repeat/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-repeat/kernel.log
79249623c3df32163c0b0dcd48fd768b3e464d591aa36326a27fff4da2583865  bios-repeat/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-repeat/stderr.log
d6b7aa40ce4a1a4284719f2fb25a62b6ac9e9ff331ce540a1d3ccebe6be0ff75  uefi-verified/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-verified/kernel.log
5f9d8da2557eec75d1b62597478632b480000a609a849d253b005feb4ae42e18  uefi-verified/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-verified/stderr.log
3e5d794b94bc2af5729539451358c1e21f217fcfc37020777ae084ff36e71e33  uefi-repeat/serial.log
680ee9884ed79ac8e0c77745e915b909ce5756abc6360adae52fe26aa415beac  uefi-repeat/kernel.log
be16f9f5a7c5b4bf4015ab0f8825fce5cf6c08167758522701e82307d81b7b42  uefi-repeat/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-repeat/stderr.log
f999786b899fa1a283ef1b5069b002317bcdaf25da455c1a5f8b18e029a4d868  bios-verified/screen.png
e070bd463c66b0ade72ff6ce8bf1842e72bce50c5f6e6903b8a176be09082a0c  uefi-verified/screen.png
```
