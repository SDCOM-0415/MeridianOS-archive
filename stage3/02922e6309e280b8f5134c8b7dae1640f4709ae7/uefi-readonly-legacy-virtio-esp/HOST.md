# S3-BOOT 传输对照：单 ESP 测试盘的宿主核验

2026-12-28（UTC+8），隔离 Linux x86-64 容器。主仓 `KSL-SERVER/MeridianOS` 提交 `02922e6309e280b8f5134c8b7dae1640f4709ae7`，树 `fc08f7be196472b3e58755d797cfa166874ada08`。本次只制作并回读一次性合成介质；不运行来宾、不挂载、不访问真实块设备。没有修改产品、接触部署授权或使用任何实卷资料。

## 为什么单独对照

- Stage 2 并非从未从**只读独盘**引导过。[fatcheck.py:208–238](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage2/1d65759865a8036a37132a0e362773a30e1bce57/fatcheck.py#L208-L238) 的只读回退用例不接光盘；[shell_qemu.py:67–80](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage2/1d65759865a8036a37132a0e362773a30e1bce57/shell_qemu.py#L67-L80) 使用新 OVMF 变量副本、`readonly=on`、过渡 Virtio（modern 和 legacy 均开启）、`bootindex=1`；[UEFI 日志第 14 和 37 行](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage2/1d65759865a8036a37132a0e362773a30e1bce57/uefi/full-test.log#L14-L37) 记录双 FAT32 分区和 RAMFS / TTY 通过。指定固件引导优先级的结果不等于通用真实硬件默认发现，也不能确定固件当时走哪一套 Virtio 接口。
- 本修订[默认双固件记录](../installed-empty-home-selection/QEMU.md)的[固定回归脚本](https://github.com/SDCOM-0415/MeridianOS-archive/blob/f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da/scripts/qemu.py#L87-L108)由 IDE 的 `fat:rw:` 引导，纯传统 Virtio 是另一块可写测试盘。核查存档 `e6446ac9573c2bbdb67b4221f7d6b8c2001b8e54` 的完整树（3,699 项，未截断），该主仓提交下只有这一组记录。
- 本夹具仅用于区分**当前默认维护 PE、无 DATA、单 GPT 盘、仅传统 Virtio、只读后端、全新 VARS**的固件引导路径。权限位不是来宾可见只读的证据；另行引导时须核对 QEMU 实际驱动参数、QMP 只读状态及前后计数/摘要。不可借用维护 PE 声称已安装系统验收。

## 复现与结果

输入直接沿用上述同树干净构建的默认 `build/esp/EFI/BOOT/BOOTX64.EFI`，未重建或执行它。需重建时，主仓固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，其余环境同上述记录。使用 Python 3.13.5、dosfstools 4.2、GNU mtools 4.0.48，在该主仓根目录运行（`EVIDENCE` 只指向本记录脚本目录，原始介质仅存在于自动分配的新临时子目录）：

```sh
# 有该默认构建时可跳过第一行
make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check
python3 -I -B -u "$EVIDENCE/esp_only.py"
```

**宿主夹具通过**。仅一个 66 MiB、单硬链接、模式 0444 的 raw 普通文件。保护 MBR、双 GPT 头和两份表的 CRC、互指关系、分区边界、全零间隙及无其他分区均通过。FAT32 ESP 64 MiB，LBA 2048–133119，512 字节扇区；另核对 BPB 备份、两份 FAT 和分区与已检查的 FAT32 原件逐字节相同。`fsck.fat -n` 返回 0，计数 4 项（卷标、两目录和一个文件），933/129022 簇。整盘偏移 1,048,576 字节处 `mdir -b -s` 只列出 EFI/、EFI/BOOT/、EFI/BOOT/BOOTX64.EFI；`mcopy` 从该偏移回读的唯一文件与 476,160 B x86-64 EFI 应用逐字节相符。

```text
GPT header=1 CRC=eae78c82 table=2 CRC=bfbdcd50
GPT header=135167 CRC=1e1685db table=135135 CRC=bfbdcd50
```

SHA-256：

```text
869e11d921322ce78bfcd8ae1cc414b85a8a7d01cf06618f3968fea2082065c0  esp_only.py
599a2d0429926d3cc8399143fcfdc2a18f02250181f8a2e3ba416c2047a7a78e  host.log
fab82cdd8fb9b5bfd4ed5a0681b5f3aa0b9ddc9cdb3d74cbd84b737ed968d07c  BOOTX64.EFI (input and readback)
29e8f217dbc965526cbc49afdd238cba78eaf67fa314ca169c8c9568855fe337  FAT32 ESP
de08e2fc91778ebba412575dafec056f47c80dc482c6c151c869054b263f02bb  esp-only.raw (69206016 B)
```

本记录无来宾截图；EFI、分区及整盘文件不入仓。无 ROOT、HOME、DATA、安装标记、服务或登录。未验证部署系统从硬盘独立引导、Legacy、真实硬件或生产就绪，不勾选路线图。
