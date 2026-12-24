# 3A：Live 资源、分页 RAMFS 和系统语言合流复测

2026-12-24 UTC，独立 x86-64 容器，非 CI、非真机。使用合流提交全新检出，客机实测不沿用独立候选结果。父 7be3787194971e0f01a49847eac98507b5dd12f5；候选 6701108d9072b9c3c9d250f65dd79422c19a5094，树 15d8a48dc6f1ac6da7b0141c7eb9fa0d2277bcf7。

相对直接父提交的唯一产品修改：src/resources/resources.mk 的 LIVE_RESOURCES=1 分支内，仅在 RAMFS_PAGES=1 且 CONFIG_LANGUAGE=1 时，对 Live 专用 resource-kernel-locale.obj 追加私有 Clang -Oz。不改容量、默认功能、语言语义、存储/启动代码或普通系统。本次不启用 LIVE_RESOURCE_READ、SERVICE_RETRY_POLICY 或 IPC_CLOCK_QUERY，无四开、性能或里程碑完成结论。

## 构建和差分

Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU Make 4.4.1，工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da（make tools 校验本地固定副本）。仅预置工具缓存。10:23:05–10:23:57 UTC：

    nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 RAMFS_PAGES=1 CONFIG_LANGUAGE=1 all check iso usb

- 构建退出 0：5 个宿主程序、23 项 Python、ISO/USB 通过。Live PE 1,030,656 B，距原上限 1,031,680 B 余 1,024 B；普通 PE 482,304 B。修复前独立基线 1,032,192 B 超限 512 B，历史失败及辅助脚本纠错另见单项记录，不改旧证据。
- 与独立候选 b59d1eb0e86a169f1d81697496c2c542145b8543 对比，7 项原始产物哈希均不同。普通 PE 仅 8 字节差异，Live 仅 20 字节差异，全部定位到 CodeView GUID、Live 所嵌普通系统的相应 GUID 及重算的 PE cksum。普通和 Live 的 .text 分别逐字节相同，无其他 PE 差异，资源清单不变。
- 同参数 make -Bn all check iso usb：三开选项的 8 种取值与隐式默认对比直接父，只有三开多一处 Live 语言模块 -Oz。缺依赖的 3 组非法选择仍拒绝。与 be56a8e 基线比，默认构建计划归一路径后 312 行相同；受影响的 shell.c、shell_file_commands.c、shell_tools.c 默认预处理去空行后逐字节相同。未另建或启动默认镜像。另在独立目录仅编译上述普通和 Live 语言对象，依次三开、关单页、三开、关系统语言、三开、原样重跑。五次分别与相应干净构建一致（仅忽略 COFF 头时间戳），第六次无须重编。
- 宿主只读检查 El Torito、USB、FAT16/32 与镜像内 EFI、资源及许可证；mrd-resource pack/check 和三份生成 include 一致，拒绝两份旧表。有效资源 38,155 B、172 组英简繁。
- 复用独立候选的外部夹具，在合流源码上重新编译运行。Clang -O2、-Oz 各测 8 种清单输入（有效 + 7 种回退），逐一验证 172 组文本及指针、504 个字形。模拟配置/设备回调，每场景 72 种配置组合、63/63 借还、54 次读取、无设置保存。

## 两次真实 Live ISO

同一合流提交的只读 ISO，QEMU Q35 TCG、单核、256 MiB、无网络、额外临时测试盘，独占顺序启动。独占窗口内的外部驱动命令 bash guest-runner/run.sh both t1 iso，使用固定 qemu.py 客机参数、QMP、COM1 和 PS/2；大文件 cat 单条限 180 秒。QMP 双连续稳定画面与源码字形对照，只留文字摘要。

- SeaBIOS 10:25:47–10:26:22 UTC：69 个命令及输入步骤，语言页 14 行 81120 像素、内存盘页 21 行 121440 像素相同；空闲 KiB 255864→255860→255856→255864。
- OVMF 10:26:22–10:27:16 UTC：69 个命令及输入步骤，语言页 14 行 81120 像素、内存盘页 21 行 121440 像素相同；空闲 KiB 207624→207620→207616→207624。

- 两者均看到 media copy verified; font+locale bytes=38155。第一终端英文阶段未出现首用标志；lang zh-CN 后出现 glyphs=media；lang systemx 触发中文用法后出现 messages=media，之后各不重复。VT2 PS/2 与 VT1 COM1 分别执行 lang system，均返回 System language: en (English). Not saved.；切换 VT、简繁和非法参数保留值均核对。
- 32×128 B 写满，拒绝再追加 1 B，cat 原文和 VT2 副本逐字节相同，固定 1 KiB 追加接口仍拒绝，缩短、删除、回收后槽位 0→1→2→0。两设备从首个提示到结束读量未变，写入和 flush 均 0，前后介质及测试盘 SHA-256 相同。未启动合流三开 USB，未安装或验证真机。

## 产物身份（不附产物）

    3a8698eeca0f617204d0e6eaf10ca26464d613f38ec337debca8379d5c401310  build/esp/EFI/BOOT/BOOTX64.EFI
    63065518111a3beb529197c4fd045f24d1171ab0ae9f99dd91c3167aefa15a7e  build/live/BOOTX64.EFI
    1d2a4912736288d7095c8c9c01d96df466a735cec77c902015f24d716c564a99  build/kernel.pdb
    1181a21c26edf3e6dfaf7112a264f57bfc3a4a99ed96a2b0b38084947dd21e0b  build/live/kernel.pdb
    531233b50db244b87ee5ff1c550971b12051688185a47f7b548aa457d4b0c35a  build/meridian-bios.img
    0a08ec58d922c04b448a4b7ca5fdfbc595b304fdd7cc258b60da8f1df9660e83  build/MeridianOS-x86_64.iso
    600feb5d0b08a60683f3bc2b78deac091e4a40ed74a3f14b256a76784b99c706  build/MeridianOS-x86_64-usb.img
    a52da42a0926c911f939991964ac811d4f98c5e6b669968bd68c88c53e85b40a  build/live-resources/MERIDIAN.RSC

## 日志 SHA-256

    7a7ac4de518657ce33636ab4a9182670ce843482ab5dc918be97779a282e475a  matrix.log
    ad8c13c1bcf05a6e8dc70c63e8f07dcc9f87db3d3b0e652b1fb8a301c277652b  leaf-controls.log
    1fba1a1ddd1f2751cd6b9540ffc50566e5ff9855316483e707042841eeadc0c0  combo-build.log
    42edca275448c44a4f0393a4610443b3426aa03a092caae4813de47207c55b64  controls.log
    8c6763f012959da4ca1a7e72b5de0067bb155a7ec47e07414e8fcc06a64c36f7  media-check.log
    4f72c50ad46c6a9e79ef9e4b6682a63c1e87905bea20db96d88c2f287acb000c  host.log
    63a0c0365a818c06adca7e90b44de514ffe75eedcf4420945e739401ddaeb042  guest-t1.log
    e67ca1954fc43ca06fd9f0b3155fb8f5743f2f70d2b45dc36a7de40b0760839a  proof.log
    5666d7a5b287b91d145ac359b9cee11d778cece3daa53375449ba086b994b0cd  frames.log
    535a9dcb0c9877b1c41cabebf61d56573801fce23f342d72d8a31145a1824c40  ramfs-v2.log
    18d8827ff444ea3d9eda0f1d98a49d8307149ec01fa938995ed1467195568ca1  bios/kernel.log
    008261f9b3acd6261ece199f0d05b102aa3159b519f64edaa91b5e0aca6321c0  bios/qmp.log
    eaa5b6e5c9c36a31afbdb2a759a656a666c514353515b9d014305a046b09d2b0  bios/serial.log
    980764a2faf6abff45f33c81f8144823a0d6e95207725d7ed5c15363536df8ca  bios/stderr.log
    493008bdacd194daf333154345778338175159a7ce50c9a58faed0cc6fbe5af3  bios/run.log
    756e8236e0d0fa85e826a845b7fc158e95a236a8f69bbc684bb4bf0b0f64a228  uefi/run.log
    bebd91398ff873a24969064e1aabfa8debc2707493626ea1f395b4d03cee5867  uefi/kernel.log
    ae72445c73ad3a1648c30b2e7551be54a375ed973d689d8341c9d7517ccac99a  uefi/qmp.log
    8efbeb49adefe1e58ed9c043186ba49e0b4ca1834ec435094afd76fc3695e346  uefi/serial.log
    98127af0ec4116a46fa45481de09f43ec485387b35641989b47eaf99c52991b6  uefi/stderr.log
