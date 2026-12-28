# 用户页表空槽复核：SeaBIOS 与 OVMF 实际回归

2026-12-28，主仓 `ab71a8bf175e3ee402960b7749854b0ace9d9b87`，受测树 `c127ee16b10836ad8536b4f73bee7f74c77d4b93`。干净源码加相同冻结补丁，默认和内置父子诊断各执行 `make all check`，均 5 项宿主程序及 23 个 Python 用例通过。实际 QEMU 仅由根代理在宣布后的独占窗口使用。

- QEMU 10.0.13、TCG（QMP 确认），q35、1 vCPU、256 MiB，无网络。使用项目固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 工具的 qemu.py，私有临时镜像及变量盘。只接脚本检查过的临时测试盘副本。
- 默认配置 `make -j1 -k BUILD=<default> smoke`，SeaBIOS VBE 和 OVMF GOP 的冷启动及复位均通过，含页面/堆、PCI、PS/2、PIT、合作线程、临时 Virtio 读写恢复、TTY 目录和画面隔离、串口、回显、Ctrl+C 与隔离 #UD。
- 诊断配置：`PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_HANDLES=1 NATIVE_WAIT_DIAG=1 NATIVE_WAIT_IPC=1`。用 [专用检查](family-scoped.py) 核验两固件各冷启动和复位，4/4。16 B 真实 IPC 正常，等待方醒来一次、退出状态完整为 2147483650、重复等待拒绝。子进程 CPL3 timer 14–16 次，均恢复，实际抢占 7–8 次。画面只记录启动到维护入口，诊断数字来自同次真实 UART 日志。

```text
OVMF cold    child-timer=14 child-resumed=14 child-preempted=7
OVMF reset   child-timer=16 child-resumed=16 child-preempted=8
SeaBIOS cold child-timer=16 child-resumed=16 child-preempted=8
SeaBIOS reset child-timer=15 child-resumed=15 child-preempted=8
all four: sent=16 received=16 wakes=1 recv-wakes=1 repeated=1
```

PNG：[默认 SeaBIOS](default-bios.png)、[默认 OVMF](default-uefi.png)、[诊断 SeaBIOS](family-bios.png)、[诊断 OVMF](family-uefi.png)。仅以上四张。默认回归后第一次调用诊断脚本误写为 `python`，宿主返回 command not found，**该尝试没有启动诊断虚拟机**；改用 `python3` 后完成 4/4。无测试失败被省略。原始 PPM、全量日志及镜像不进存档。

这些是真实来宾维护/内置进程诊断，不是正式已安装 ROOT 切换、已登录普通用户、服务首读或新时限验证，不能据此认为旧挂载超时已修复。路线图未新增勾选。

## SHA-256

```text
0bd3df6b659450855a12aa838a8bfba8bef714dfd465927456ce38677101a9b1  default-build.log
d46b2f6949af336ffad8462aef04f8efb3cad328fb3eb27a73bfd2da014de58f  family-build.log
06b89ecd207ccd9d75f08929fb1710875e0267cf0560719bebfb50ab5b3ab95e  smoke.log
3bb5c755858b77a8d95e032b2170831d64566b95ba60c0022036a887195f20b5  family-setup-failed.log
5ef98f3904dc75efd596c54fe2e987b9c5391b566017f8ce261746c3c3d18402  family.log
548926ddaa6fbdaf147f0da0ea301f7b6eb1e7ccaa7533614f86d233aabd590b  default/qemu-serial.log
358d35537715802db74094891bda1ef4e263cdd1f5aa2977a102a9fa12eab8b7  default/qemu-kernel.log
6c2431fd824ded653309a66ea3f0ec14607fce34ddc02624d35beae605cafe79  default/qemu-qmp.log
9680b0b2c919191be90f25bb59e5a9462b02aa9e87eb0d1fd60b861380748d2e  default/qemu-stderr.log
0d5eec1f08bbb9e0d1564854dc7ef427e1e8fbe2125d7b36089dbf614b0dfc8d  default/qemu-bios-serial.log
6b7a15c866745b627f540e61b81090c6ec7c71d0f8cd03df4bc4bd4925ae0a07  default/qemu-bios-kernel.log
92fc9c401bf7a3e274635ea9c57a6c3118641c8de1d3c1ea4d3bcc83fb95abff  default/qemu-bios-qmp.log
db05b2cac9a7ac3090d6c28f1c6ea0e918cf36dfe88ca39cc0c7b07ccc9f0daa  default/qemu-bios-stderr.log
8fb74a3b597dcb265fb40c6eb4a94b5829e04b1a843b377ab9a13ca342d1d0d8  family/scoped/uefi-serial.log
95537846744ec997af9ac48c39f2ab71b3f1ec72f708f743739641b5281f3766  family/scoped/uefi-kernel.log
3eaaa4ecbf00e67905e5a2efed7d3a3637d78064386c47e904842954ef5dd639  family/scoped/uefi-qmp.log
48e11b05d03436899538266eca706019e7f68043c31bc21b774d0ab810537863  family/scoped/uefi-stderr.log
52261b258ccd8df90257194826464c6fb3f5df8a53bb07498870709bb53c4262  family/scoped/bios-serial.log
841067dc6c6448999738826f1e09a61fe8c5967d987931cbaecaf6223b7c2a66  family/scoped/bios-kernel.log
c65278a1b788a1507b8aaf7c13c17b20333b078cd7d008d4e078618a3c4a2cb3  family/scoped/bios-qmp.log
48e11b05d03436899538266eca706019e7f68043c31bc21b774d0ab810537863  family/scoped/bios-stderr.log
fcd212fb48699038dc101a2b450797414a93d7f628cefe81374d337bcf355bc9  curated/default-bios.png
23d64e59a14f6968549f304a42383d2af4e0fdb824ec4b8202050b45b5d74aba  curated/default-uefi.png
7c851c370162185244b82346981a35c42d89302c4403d3f0402ff177f86088a3  curated/family-bios.png
02c020bb3429ff398965d73ac3d9bdb01d7cc7192ab895acbd29798774336bbf  curated/family-uefi.png
```
