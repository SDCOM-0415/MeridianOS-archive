# 布局 B：OVMF 维护入口的来宾三分区只读查询

2026-12-28。宿主制备和实际维护 EFI 源码均为 `ab71a8bf175e3ee402960b7749854b0ace9d9b87`（树 `c127ee16b10836ad8536b4f73bee7f74c77d4b93`）；随后的 `d1a15540742e05c892cf4f6365a47092ad6953e1` 仅改文档。真实 OVMF 来宾只测维护入口，不是正式根卷启动。

- 使用 [同批宿主夹具](HOST.md) 的原布局 B 制备/读回函数制作 192 MiB 普通文件。ESP 是该树的公开维护 EFI（SHA-256 `ae870d7945227e5274fd0744f135c4deab7c40057d23a2d8b08e30e0f36e3d98`，无 `.mrdroot`），ROOT 仅放惰性文本与空目录，独立 HOME 卷根为空。没有已核准部署记录、账户或密码，也没有已有系统卷。
- 根代理按已宣布的独占窗口运行 QEMU 10.0.13，TCG（QMP 验证）、q35、1 CPU、256 MiB、无网络。两次冷启动各从干净 OVMF VARS 副本开始，无 bootindex、无手选启动。QMP 仅见同一个只读传统 Virtio 盘及固件 pflash；Bds 日志将启动路径匹配到该设备的 PCI 1af4:1001 00:02.0。到达真实维护 TTY 后才用 QMP 按键输入以下只读查询。
- 两次 `disk partuuid` 都只看到一个磁盘，三个 GPT 项的 PARTUUID、起点和长度与本轮合成预期完全相符；按 ROOT PARTUUID 调通用 ext4 查看，得到预期文件系统 UUID、16384 个 4 KiB 块、根 inode 2 的 0:0/0755。
- 用通用 ext4 查看规范空 HOME 返回 `ext4: invalid metadata.`，与该公开探测不接受仅点项的大目录记录一致；HOST 中的部署专用 HOME 检查**仅在宿主**接受同一卷。用 HOME 的文件系统 UUID 当分区 ID 查询返回 `GPT: PARTUUID not found.`。这些不证明正式来宾挂载 HOME 成功。
- [第一次](cold1.png)、[第二次](cold2.png) 是真实 GOP PNG。盘前后 SHA-256 `172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082` 不变。没有文件系统写入、套用引导授权、切换 ROOT、启动正式服务、登录或持久化，也没有把 GPT 路径算作 Legacy 引导。阶段路线图不变。

同一组真实 UART 输出的要点：

```text
GPT: read-only disks=1 partitions=3 shown=3
ESP first=2048 sectors=126976
ROOT first=129024 sectors=131072
HOME first=260096 sectors=131072
ext4: read-only UUID=619dcce2-330a-4110-9d98-7f342c00d731 blocks=16384 bs=4096
root inode=2 uid=0 gid=0 mode=0755
ext4: invalid metadata.
GPT: PARTUUID not found.
```

复跑使用项目钉住的 qemu.py 和匹配 OVMF CODE/VARS；启动脚本所有 GUID 都是本次惰性夹具的非保密合成值：

```sh
python3 boot-b.py "$sample_raw" "$expected_sha256" "$esp_partuuid" "$root_partuuid" \
    "$home_partuuid" "$root_fs_uuid" "$home_fs_uuid"
```

全量日志只留 SHA-256（无 PPM 或镜像）：

```text
c623d374885f27de193f24ea1a74d48a6011ec83b6b09e6665d1d960be71d650  run.log
1da0ca443d7f3e65ce5c3e3f78d89a3586eefb164ea86e6ac21a011c83781ce1  cold1-serial.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  cold1-firmware.log
2201c0048ed4d8b0314ed8d3192be6baa4a3e64e8c1844f4eec3b243f8790e6b  cold1-qmp.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  cold1-stderr.log
1da0ca443d7f3e65ce5c3e3f78d89a3586eefb164ea86e6ac21a011c83781ce1  cold2-serial.log
177651da97502edd1ae1293acde21ea5f79fed28b9914b765d3d7cbfda0b7820  cold2-firmware.log
ddfcfb354e31305bb0d9fe3464b107542b5fc4db6ab6c057f1bfd0de4c19df94  cold2-qmp.log
ac7063b46844def66940848606f20e1a532e29477f0cf08316b3c0a638a44410  cold2-stderr.log
ddfc94cd94b242e236a8c4346f0f15088e767687aab4885363c1ed3ea9619044  cold1.png
643776bc11f2e26f23c1926656bce3a2c71644676f9d2f57dae091b1e4eceb23  cold2.png
```
