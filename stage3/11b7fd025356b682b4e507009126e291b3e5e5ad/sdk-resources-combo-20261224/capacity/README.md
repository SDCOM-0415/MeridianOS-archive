# 3A：Live 资源、分页 RAMFS 与系统语言三开组合

2026-12-24 UTC，独立 x86-64 容器，非 CI、非真机。本项在独立候选树上验证。父 be56a8e21c38ff5936a9cd722e566acfd088eec5；候选 b59d1eb0e86a169f1d81697496c2c542145b8543，树 85a1383d059744071256a9960f7c26b85bcf617c。

唯一产品修改：src/resources/resources.mk 的 LIVE_RESOURCES=1 分支内，仅在 RAMFS_PAGES=1 且 CONFIG_LANGUAGE=1 时，对 Live 专用 resource-kernel-locale.obj 追加私有 Clang -Oz。不改容量、默认功能、语言语义、存储/启动代码或普通系统。没有性能、四开或里程碑完成结论。

## 构建和差分

Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU Make 4.4.1，工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da（make tools 校验本地固定副本）。新检出，仅预置工具缓存：

    nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 RAMFS_PAGES=1 CONFIG_LANGUAGE=1 all check iso usb

- 原三开在 BIOS 布局处退出 2：PE exceeds the BIOS payload limit (1031680 bytes)。1,032,192 B 超 512 B，无 ISO/USB。原日志 SHA-256 0d4915d2aa52ea010dba4ca7206104a3089a81dadb50faa8dfee05468fa2f133，不改旧证据。作为基准，资源 + 单页双开 Live 为 1,029,632 B。
- 新三开退出 0：5 个宿主程序、23 项 Python、ISO/USB 都通过。Live PE 1,030,656 B，减 1,536 B，距原上限余 1,024 B。语言对象 .text 2,126→629 B，数据与全局/未定义符号不变。Live .text 虚拟 378,893→377,405；512 B 对齐后原始 379,392→377,856。.rdata 原始仍为 622,592 B。86 个 COFF 只排除各自文件头时间戳后唯该语言对象变化；内嵌普通 PE（482,304 B）、普通 PDB/map、BIOS 镜像、模块配置和清单逐字节相同。
- 另用同参数 make -Bn all check iso usb 比较三个开关的八种取值及隐式默认，仅三开有上述一处编译命令差异（归一检出路径）。三组缺依赖选择仍拒绝。非三开仅验证构建计划，不冒充另一次完整构建。
- 宿主只读检查 El Torito、USB、FAT16/32 与镜像内 EFI、资源及许可证；mrd-resource pack/check 和三份生成 include 一致，拒绝两份旧表。有效资源 38,155 B、172 组英简繁。
- 单独用 Clang -O2、-Oz 编译实际语言代码，搭配 Live 资源代码与模拟配置/设备回调；每档 8 次独立进程（有效、空指针、短/长、错头、错字模、错文本、错末尾）。逐组核对 172 个语言键、两种译文归属快照或内嵌表、504 字形；每场景 72 种配置组合，缺提供者、空函数、异常状态、零代次、非法语言或释放失败均保留原语言。每场景 63/63 借还、54 次读取、无保存，结果相同。
- 首轮辅助检查失败已保留：初版比较器误将 map 的 .rdata 输入长度当 PE 最终长度；改为逐一验证对齐与调试/导出目录后通过。宿主夹具 freestanding main 初版遗漏显式返回值触发 -Werror，补 return 0 后通过。另有首轮 RAMFS 像素脚本把 C 转义的反引号当作数字 0，覆盖了参考字形；正确解码并防止重复后重验原图，语言页日志摘要不变。以上均未改产品，像素复核无须重启客机或重新抓图。

## 两次真实 Live ISO

仅此候选的同一只读 ISO，QEMU Q35 TCG、单核、256 MiB、无网络、额外临时测试盘，独占顺序启动。外部驱动命令 MERIDIAN_VM_WINDOW=approved bash guest-runner/run.sh both t1 iso，使用固定 qemu.py 客机参数、QMP、COM1 和 PS/2；大文件 cat 单条限 180 秒。QMP 双连续稳定画面与源码字形对照，仅在本地复核，本批此项不附图片。

- SeaBIOS 10:19:33–10:20:28 UTC：69 个命令及输入步骤，语言页 14 行 81120 像素、内存盘页 21 行 121440 像素相同；空闲 KiB 255864→255860→255856→255864。
- OVMF 10:20:28–10:21:26 UTC：69 个命令及输入步骤，语言页 14 行 81120 像素、内存盘页 21 行 121440 像素相同；空闲 KiB 207624→207620→207616→207624。

- 两者均看到 media copy verified; font+locale bytes=38155。第一终端英文阶段未出现首用标志；lang zh-CN 后出现 glyphs=media；lang systemx 触发中文用法后出现 messages=media，之后各不重复。VT2 PS/2 与 VT1 COM1 分别执行 lang system，均返回 System language: en (English). Not saved.；切换 VT、简繁和非法参数保留值均核对。
- 32×128 B 写满，拒绝再追加 1 B，cat 原文和 VT2 副本逐字节相同，固定 1 KiB 追加接口仍拒绝，缩短、删除、回收后槽位 0→1→2→0。两设备从首个提示到结束读量未变，写入和 flush 均 0，前后介质及测试盘 SHA-256 相同。未启动三开 USB，未安装或验证真机。

## 产物身份（不附产物）

    4cc95b724e070e6f6c54501190eabf597976ee06ef46b985d07961cb9c9b7bc8  build/esp/EFI/BOOT/BOOTX64.EFI
    2647bdcc58dfefeb92fc13a4bfa92e2f3018127249a5fd28f4808bdff8097c35  build/live/BOOTX64.EFI
    3df7e0616d941284048edd9c49ce1f3f32c107e8fa795ad803f7ec2360637d87  build/kernel.pdb
    c9a428aa897c05af07e6bc703f8718db5e0374dede406c6387395ea2f8d01e19  build/live/kernel.pdb
    3eab98fadc5838c6596d9f5aff37bb1cd84ebdce17624204971d4047eacba1af  build/meridian-bios.img
    75fb5d3a0a8ecb7e706fca17c180590ec451a5cc6843dce3d21e3aec1b117cb6  build/MeridianOS-x86_64.iso
    d2ecdf743b7ecc3692fd0adb941f1c90b5d47c464f72f367b0265afd49016dca  build/MeridianOS-x86_64-usb.img
    a52da42a0926c911f939991964ac811d4f98c5e6b669968bd68c88c53e85b40a  build/live-resources/MERIDIAN.RSC

## 原始日志 SHA-256（不附全量日志）

    f0e710474178be409928087a7ca2e2499998f0cb41986542373f610208008e6f  matrix.log
    3f4d604b80362cc0e4b8e3340e74b3cf70932f093f3cb994b27e54529ec71746  combo-build.log
    50ce04b33afa68a33734d2de7f6ed3b3cf0689aef7cf6611a8364afd8bb24a3f  fit-check.log
    5a079a79dfbdc46e162b8737bf88ee4c2375f366cfed4cd104403aa1f4d7f9e9  fit-v2.log
    8c6763f012959da4ca1a7e72b5de0067bb155a7ec47e07414e8fcc06a64c36f7  media-check.log
    6e376d8d4a6ed0ad37d06fb9b355299ea95eaef4e896bcb5ee48021100343103  host-01.log
    7ad79e94326c59c140d44bdc723e88c74ba7ea550a4d6dee525a2b58a5961ed4  host-02.log
    8de2bddbe7d94d204ef93412d17d80dd3170408f63aed8e46724fe2921b61b92  guest-t1.log
    e67ca1954fc43ca06fd9f0b3155fb8f5743f2f70d2b45dc36a7de40b0760839a  proof.log
    5666d7a5b287b91d145ac359b9cee11d778cece3daa53375449ba086b994b0cd  frames.log
    7d71274a0c6b0bfd4c8d835ecf244a17613311775cd34b1151c4e0a1b0e5a689  ramfs-pixels.log
    535a9dcb0c9877b1c41cabebf61d56573801fce23f342d72d8a31145a1824c40  ramfs-v2.log
    18d8827ff444ea3d9eda0f1d98a49d8307149ec01fa938995ed1467195568ca1  bios/kernel.log
    0f400b1b1097a56af26178806063656b55fe4b12912694a4cac6eda3ae34f989  bios/qmp.log
    eaa5b6e5c9c36a31afbdb2a759a656a666c514353515b9d014305a046b09d2b0  bios/serial.log
    980764a2faf6abff45f33c81f8144823a0d6e95207725d7ed5c15363536df8ca  bios/stderr.log
    493008bdacd194daf333154345778338175159a7ce50c9a58faed0cc6fbe5af3  bios/run.log
    756e8236e0d0fa85e826a845b7fc158e95a236a8f69bbc684bb4bf0b0f64a228  uefi/run.log
    bebd91398ff873a24969064e1aabfa8debc2707493626ea1f395b4d03cee5867  uefi/kernel.log
    17c78eeee465dd40a2a4c048ebb11eaa633aebe2b408e7b213e7bd9b2b5ce45e  uefi/qmp.log
    8efbeb49adefe1e58ed9c043186ba49e0b4ca1834ec435094afd76fc3695e346  uefi/serial.log
    98127af0ec4116a46fa45481de09f43ec485387b35641989b47eaf99c52991b6  uefi/stderr.log
