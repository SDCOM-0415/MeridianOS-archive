# v0.2.3 Windows VMware 发行版回归

2026-12-28，主仓 KSL-SERVER/MeridianOS 完整提交 25cc72337809b9977805554a154dbd7f94f65f14。Windows VMware Workstation 17.6.4，WHP，独立无网络临时来宾，2 vCPU，常规 4096 MiB，分区管理和部分异常用例 1024 MiB。BIOS 与 UEFI 均通过 COM1 交互，COM2 收集内核日志。使用预建机的 PCI 桥布局，未挂接用户现有磁盘。

## 介质和方法

- 新版 ISO 见上级目录。SHA-256 为 f8db1937fcf21d843ecd1125332ed68ba5d3c76f66a90b8d4c5bc2a865c65b9b。升级基线 v0.2.2 的 SHA-256 为 9bcf493975e5c6af8acab666f43fba30cecd8fbbafc87ab6efd839b22470043f。
- Windows Python 3.13 通过 vmware-vdiskmanager.exe -c -s 256MB -a lsilogic -t 2 blank.vmdk 创建独立平面盘，在 VMX 接入 SATA 0:0。Live 挂 IDE 光盘，硬盘冷启动使用新 VMX 且没有光驱。vmrun.exe -T ws start case.vmx nogui，正常用 shutdown 关机，fault 转储后仅停止对应测试机。
- Python 串口驱动按 bios、efi 分别执行 live2、3、2、stress、panic、manage。具体命令及交互见 win 下各轮 serial.log，内核记录见 kernel.log。已在 win 上用 python.exe audit.py 核对日志、对比 Live 盘和等容量全零数据。audit.py 使用执行时的原目录和空盘，存档日志名增加轮次前缀。失败与环境问题见 attempts.log。CI 证据另存 ci，与下表分开。

## 结果

| 项目 | BIOS 与 UEFI 实际结果 |
|---|---|
| live2 | 两边各调用 40 条发行版命令。RTC、时区、环境变量、PCI、调度演示、TTY、三语、RAMFS、编辑、通配符、重定向、删除、错误输入、取消安装、空盘升级拒绝、重启和关机有对应回显。整盘哈希前后一致 |
| v3install、v3cold、v3readback | 安装到 256 MiB 空白 SATA 盘并移除介质，FAT32 文件和简体中文设置经冷启动保留 |
| v2install、v2cold、upgrade、v2readback | 从 v0.2.2 安装、写入文件与设置后升级到 v0.2.3，读回两个文件、空文件目录项与语言设置 |
| same | v0.2.3 到同版本拒绝 |
| soak3 | BIOS 84 轮、UEFI 98 轮，各超过 180 秒。每轮恢复跨 VT 的半行、核对回显、raw 和取消。前后 free 计数相同，32 槽满拒绝、清空、超长输入拒绝正常 |
| fault、fault3 | 人工触发 #UD，两边记录向量 6、寄存器与 panic。预期的停机，不证明内核故障隔离 |
| manage2 | 256 MiB 首次建表两边均超过 300 秒，超时。VMware 单扇区扫描，未证明永久卡死 |
| manage3 | 128 MiB 临时盘在两条链均完成首次建表、新建 62 MiB 分区、格式化、挂载、写入、卸载、重新挂载读取以及删除。卸载后原 RAMFS 文件仍可读。此结果不覆盖 256 MiB 的超时 |

## 边界

未取得 VMware 屏幕截图，前次 captureScreen 要求来宾登录。证据为真实串口回显，不验证屏幕字形、键盘或全部参数组合。默认 Live 未挂 FAT32，模块 6 返回 -7。两条链都回退 PIC、无可信随机种子，PCI 扩展访问与 IOMMU 隔离未经验证。未在 win 上构建可选内核、用户态服务、SDK、实验性 ext4/HOME、USB 或其他设备档。未验证真实硬件或断电注入。未改变任何里程碑状态。
