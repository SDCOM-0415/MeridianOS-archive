## 只读开发介质与独立准入材料（宿主制备，非来宾验收）

2027-01-02，Linux x86-64 非特权构建容器，Rust 1.85.1、Clang 19、NASM、Debian e2fsprogs 1.47.2。主仓基线 4c74aee81b06d93eb048a3e48e2d2ea38c08121d，以下 t01、t02 是该基线上不同的本地开发候选，不能混用。仅临时 0700 目录中的新普通文件，未挂载、未操作设备、未生产制盘、未制作发行物。正式 root_image.rs 的系统工具可信性检查原样保留，本次不调用其发布路径。此处与当前主仓交付候选的对应关系以各候选 kernel.base 的字节数和 SHA-256 为准。

- 独立设定 dev、布局 A、固定 q35 测试盘及 ROOT PARTUUID/FS UUID。先从准许的同次开发构建字节构造 MRDSYS、D-029 和零槽差异外不变的 sealed PE 预期值。配套原版 mrd-installed-programs 依次 manifest、pack、check-system、seal，另一独占目录原版 verify-system；额外逐字节比较内嵌早期镜像、清单、D-029、最终 PE。五个程序摘要和许可不从候选启动盘读取。
- 在未改动的离线 GPT、UEFI、Legacy 和 ext4 检查模块上构建普通文件测试夹具。bios_image.py 使用 Makefile 指定归档提交 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 与原脚本 SHA-256 99bf82f996c3394a1efa0fef3333a21cb28c0781a139a7201cf55e0c0180976b 的已校验缓存。128 MiB，ESP 首 LBA 2048、ROOT 首 LBA 129024、Legacy 从 LBA 4131 读与 ESP 相同的 PE；先做无账号标准盘全量读回，扩展时逐字节比较 ROOT 之外的全部区域、原 ROOT 源与盘内分区，以及原版 GPT/FAT 解码结果。
- ROOT 64 MiB，4 KiB 块、256 B inode、4096 inode。只用 filetype、extent、64bit、extra_isize、metadata_csum，登录档另加 ext_attr。用 mke2fs -d - 接受内存目录树，debugfs 移除 lost+found 后建立最后的目录；账号档额外检查 LoginVolume::RootA.empty_slots，并只在其新副本内加入测试记录与 HOME。e2fsck -fn 逐盘检验，不自动修复。
- 宿主用 first_account::Record::reservation 和 login_password::prepare 的原实现为 mrdtest 生成锁定 MFAC、派生 MLPV；仅用 CSPRNG 一次性输入，不保留可重用口令。检查 0:0 0600 保护记录和 1000:1000 0700 HOME、单个内联 trusted.meridian.home。独立宿主输入固定 D-029、五程序、测试账户与版本、记录摘要，按每台新虚拟机生成独立代次和租约编号。512 B 收据仅从宿主 fw_cfg 提供，不能复用，不入盘、不归档。
- 宿主编译原安装读端 ext4_probe.rs（os_installed_system、os_installed_login_files）和 reader.c + BearSSL，直接借用该整盘普通文件内 ROOT 分区，执行 os_ext4_mount_visit_v1 的 PREPARE、CONFIRM、PROGRAMS、RECHECK、LOGIN_FILES、CONFIRM，另逐字节比对五程序和两条受保护记录。不是服务进程、不是请求超时诊断，也不代表实现真实登录。

### 关键步骤与输出

```text
bash libs.sh; bash make-tools.sh; bash build.sh t02
mrd-installed-programs manifest / pack / check-system / seal / verify-system
python3 -B bios_image.py layout kernel.base bios-kernel.inc
nasm -DBOOT_GPT=1 -f bin -Wall -Werror [mbr.asm | stage2.asm]
mke2fs -q -t ext4 -b 4096 -I 256 -N 4096 -E root_owner=0:0,root_perms=0755,lazy_itable_init=0,nodiscard,hash_seed=<preselected> -O <profile> -U <preselected> -d - <new regular file>
debugfs -w -R <fixed operation> <new regular file>; e2fsck -fn <new regular file>
t02 kernel.base 773632 2347cc1ecf6e95b1305145a0c19f365cdbf8480d008d835f05629be5cab34d53
t02 sealed 773632 e827655969d7492f4988b9e71d0e9120a3c3ca85f790c7e3f0ce339cab9e897f
t02 manifest 1cc9b3243924e8593216130e4ec71c6793f98f4ba1f1b8c7c8a28ed99f1c0e81
plain: e2fsck 0; blocks=301; rc(1,2,5,6,7,2)=0,0,0,0,-6,0 (no anchors)
empty: e2fsck 0; blocks=303; rc(1,2,5,6,7,2)=0,0,0,0,-4,0 (empty slots)
dev:   e2fsck 0; blocks=306; rc(1,2,5,6,7,2)=0,0,0,0,0,0
t02 dev.img SHA256 41cfde0f8673edceb8ca6a7ad9fa3a55106969bb7c97bc1840cbc60f193d68cd
```

早期失败也计入：宿主检查器最初因静态库链接顺序报 undefined reference to os_installed_sha256_v1，改为在末尾链接原版摘要适配器和 BearSSL，不用替代摘要。t01 第一次生成用户目录后，e2fsck -fn 返回 4：Directory inode 33, block #0: directory passes checks but fails checksum。原因是 debugfs 设置非零 inode generation 后，旧目录尾校验和未随之改变。拒绝该结果并从空槽复建，仅在核实新目录、标识、空项和旧 generation=0 校验和后按新 generation 编码目录尾，随后原始 e2fsck -fn 和内核安装读端全部通过。t01 零槽 PE SHA256 5b5ea1d677b8b05327f70f1e7439e03eff171c0e4cfc4679a92a9f169d0b0317，不能把其来宾结果归到 t02。

原始宿主完整日志 SHA-256（仅保留摘要和以上结论）：

```text
c19bd84b62372ef278b5d26c0a21f1641ef2aa2e81d9da33b6cbecb582a3d98e  libs.log
a5201567f9e33b2df1f9600439cbadfb4dd08e03d44d6e9d6d6ff00b4e6b0b0d  make-tools.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  make-tools2.log
aab413ba94667b6b08e157c625616efca627e39bff230901f2d57ebc8256b4ec  carrier.log
145fdcb0104d7e822fd7bcae1e24276ad0b52124e2a66ce3eb2b7c9296b20bce  t01-dev.log
9a52472a3788eb39a4dbda82ab9a317c0d61e321d8c038296566cad33c4a898c  t01-dev2.log
0649ac06c2d1564e5264d45469d68788aa27097365ce99996674809d801f7882  t01-empty.log
ba242905952bab6bbef65efcaf2f10ef1ab4430ea2477efdaa91d0b4981530cd  t01-plain.log
a02952b29a3db5869035bbdce95da984161f9d90ab538c3290fdd188f21b81b8  t01.log
4701b80230b21d559a9ad28a1d47495a5f467a77017a841943a240c69ed43cf4  t02.log
```
