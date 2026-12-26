# 部署存储提供方：只读根卷、有限 IPC 与撤权（宿主部分）

- 2026-12-26，北京时间。主仓提交：`4c04320df9a30aafd49b00ce8e94b5b8d34011d3`。首次实测基线 `7f63a93831b3cc1d54edeb74495f85198baf70ed`，候选树 `7220aebfd948ddd34bc0afd285e6553f9c8db400`，13 项变更，补丁 SHA256 `1b6c4f31a13c16932c6bb53ee9b747204f713047bdb597170e51ff5e1ccc810b`。
- Linux x86-64 隔离容器，普通进程、无硬件加速。GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU Make 4.4.1、e2fsprogs 1.47.2、sfdisk 2.41.5、Python 3.13.5、xorriso 1.5.6。构建工具固定为 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。
- **结论：默认 A/B 两种布局两编译器都通过；可选身份与撤权矩阵每编译器 72 案均通过。不是进程启动验收。** 五个实际构建的静态 ELF 仅作为只读数据核对，不在宿主加载执行；宿主程序另行链接服务核心 C 代码。内核 GPT、ext4、模块、已发布 VFS、程序审核、存储检查、授权状态机和 Rust IPC FIFO 为真实源码；普通文件适配器模拟 BSP、设备几何、时钟、主任务、身份来源、阻塞及调用交付。没有将任何测试凭据、测试入口或仿真来源链接进部署模板。宿主无图形界面；来宾窗口另记。
- **仍缺：** 受信进程账本生产者及实际任务交付链、用户运行库绑定、真实首任务及服务生命周期、持久可写卷和登录。不能以本批核对或宿主合成凭据勾选这些项目。没有修改实盘、引导通道、普通 Live 或公开 ABI。

## 复现

从干净源码分别构建两档，未共用编译缓存。`RUSTC` 按目标调用同版编译器，只为 `x86_64-unknown-none` 指明另备的对应 sysroot；若本机已安装两目标直接用 rustc。`H` 指向随附的 `replay/` 宿主复验脚本目录，`T` 是全新私有临时目录的绝对路径。所有盘样本均是局部人工普通文件，不指定设备路径。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-programs live-resources installed-root-base
python3 "$H/fixture.py" "$PWD" "$T/default"
bash "$H/prepare-iso.sh" "$T/default"
python3 "$H/fixture.py" "$PWD" "$T/partial" --init-only
for c in gcc clang; do
  bash "$H/default/host-build.sh" "$T/base-$c" "$c"
  for l in A B; do (cd "$T/default/$l"; EXPECT_ELF=61 EXPECT_MASK=61 "$T/base-$c/read-only"); done
done

# 另一个干净目录，仅供宿主授权协议对照
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 installed-root-programs live-resources installed-root-base
python3 "$H/fixture.py" "$PWD" "$T/guarded"
for c in gcc clang; do
  bash "$H/guarded/build.sh" "$T/host-$c" "$c"
  bash "$H/guarded/suite" "$T/host-$c" "$T/guarded" "$T/partial"
done
```

默认 C 档使用 GCC UBSan 或 Clang。可选 C 档为 GCC ASan+UBSan 或 Clang；禁 LeakSanitizer；只对模块目录适配器关闭 ASan 全局变量注册，避免该机制强保留未链接的维护模块。Rust 两档 `-D warnings -C opt-level=2 -C panic=abort`，未使用 Rust sanitizer。所有样本通过打包、清单/部署复验、`e2fsck -fn` 和 `sfdisk --verify`。A 为 ROOT 普通 /home，B 为 ROOT + 独立 HOME；每卷 8 MiB，4096 B 块，GPT 镜像 64 MiB。验证时普通文件 `O_RDONLY|O_NOFOLLOW`、只用 `pread`，不挂载、不回写。只保存本次哈希；重新创建 ext4 的元数据及光盘时间可能不同。

## 结果

- 默认对照：预发布不开放路径；挂载后 `/`、`/home`、`/home2` 正确分流。两编译器的 A/B 分别 276/383 次新读页完成一轮审核，五角色掩码均为 61（不是 61 个角色），授权数 0；注入末次清单丢失，撤销旧快照、拒绝重绑，不回退 DATA 或 RAMFS。部署默认目标的 objdump 符号检查有 `os_storage_geometry_v1`，没有 source、borrow、step；显式档编入登记函数但当前生产代码没有登记调用者。
- 可选档：每编译器每布局 36 案（两个 C 核心、账本、init 失效、无来源、23 个运行中异常、7 个预检几何异常、仅 init 配对）。其中两个服务核心各完整读两次（184 / 120 字节），各只发一次 ready、收一次 stop，使用内核真实不同方向的 FIFO。临时内核借用核对 8009 字节 init；模拟首次资源不足后重试、第二次成功拒绝、借用中重入拒绝。账本每布局覆盖 35 项读盘前拒绝及端点耗尽回滚、反序停止与重放；每案结束重新分配确认 16 个主体和 8 个端点全部可用。
- 注入：缺失已知容量或只读位、容量/请求单位/来源/扇区数/地址改变，读中撤回或替换待办，UID、映射、身份、摘要或代次变化，任务不再存活，时间到期，发出或收取 ready 中途变化，介质复验中断。过期结果不交付旧内容，I/O 不在进程保护内。已入队结果按 D-028 就绪优先。无来源和仅 init 有效（配对掩码 8）都不借用、不授权。

```text
PASS ROOT A programs checked=61 static_ELF=61 build_matches=61 reads=276 grants=0 execution=0
PASS ROOT B programs checked=61 static_ELF=61 build_matches=61 reads=383 grants=0 execution=0
INSTALLED: storage queries checked: mounts and device; no process delivery
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
PASS fixed immutable init loan bytes=8009 retry_once=1 second_success_denied=1 synthetic_issuer=1 execution=0
PASS C core /sbin/mountd layout=2 records=2 bytes=184 ready=1 stop=1 host_issuer=synthetic fifo=kernel pages=4048
PASS C core /sbin/deviced layout=2 records=2 bytes=120 ready=1 stop=1 host_issuer=synthetic fifo=kernel pages=4652
PASS audited 35 early rejects before I/O, commits=77 FIFO rollback and ordered teardown, no execution
PASS no registered issuer, no grants or delivery
PASS not paired: 8, no lease or delivery
```

## 输入、产物与失败记录

默认模板 556032 B，可选模板 579072 B；默认只读盘和部署光盘分别 67108864 B 与 17729536 B。官方 `installed-root-iso` 检查 El Torito BIOS LBA 34、UEFI LBA 315 与两处正文回读；不用可选模板制盘。以下 SHA256 仅指本次测试：

```text
e582d4fdbb17dcbcf4dcd0a567de83b8b03c13088623a969f2412196080e8187  final-default/A/kernel.base
1883a44183e00f1312078a879d31546bc84da7496718d1bf217b83db087e1a15  final-broker/A/kernel.base
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  final-default/A/early.img
9e0fe814e39cb0602f2f8d893756f3617edaa4d1749f426a9d60e64a34c5581a  final-default/A/system.manifest
db1cdced206189c2d282593e73a16b2e9a0b240ec72d324c333f53452f17ad69  final-default/A/kernel.sealed
0acd10caef2f433ebb88bea7bb44e69a14033f44f6ae7c917b71d8009fca5b45  final-default/A/medium.img
c4b1b14c234105c4aaa2d98523f0e8483f26b305cbc88fe68ddf6a3bb9b678de  final-default/A/deployment.iso
e9e18b72c784be3e40495bc1a0561990a59a9c408b8607032ed98da0017ff6b2  final-broker/A/medium.img
7f3f117fd7f42218df35e3d15d419115888d2cf35dc2d331482251b33885a3d8  negative-current/A/medium.img
fb70f33b20b6319285d7b877fcacfc135b598c99826cac0eba626601aabe7cff  final-default/B/kernel.sealed
4f4e2630b443cebde8d29826fdca4d7c63362f449ab45a15879fe8adc6cdf7a3  final-default/B/medium.img
b7bacc632f98ab4c540b27469769087c2d26453179bc3f6e3143ef7fb85f3447  final-default/B/deployment.iso
6c51a65f6ca3a6f0af9619125b0086d214ed1e8cf0b8346348deb8375bf2b929  final-broker/B/medium.img
3fb15034650e5d2a0d88936a76b7c39db667d508ef409ed718b3169226fe6651  negative-current/B/medium.img
```

迭代记录：首轮错误 `E0463: can't find crate for core`，补全同版 bare sysroot 后继续；PE 曾因发布者栈帧内联报 `undefined symbol: __rust_probestack`，拆出清单复核栈帧；可选档另有 `slice_end_index_len_fail` 未定义，改用有界迭代；最初宿主 ASan 全局变量保留无关维护模块导致 `undefined reference to os_install_bind_v1`，仅关闭该 C 单元的全局变量注册后重验。以上失败不计入最终通过数。较早 GCC 60 案和旧版仅 init 夹具为迭代对照，不另计入覆盖范围。旧夹具只读 SHA256 分别为 `d5ee34232bdd300b63c0c6342170a090bdb0ac5a822d2bece1b84eaa25935013` 和 `adaf6bcb7e1eb856d752c589b33cc2c407ae952b74d3f7671cb3d530bd4f85af`。在本批默认模板上重新制备的仅 init 负样本另经两编译器核对，两布局均拒绝。使用本批负样本和归档脚本完整复跑 GCC、Clang 矩阵，各 72 案通过、两份日志逐字节一致；每套中 32 案撤销原公布视图，四份盘样本各自前后摘要一致。


## 正式父提交重放

新父提交 `eeaec5c0e0b9910b5bb24a9499846a85a8e6cb56`（树 `a08027639f3c6dea585e3cccffa76a58fe59e686`）引入单独的离线恢复代码。将原补丁不改一字重放，新候选树 `0a16d09e0475fd88f901c778ee67ed4a7ec9aa8d`。`git diff --cached --check` 通过，未暂存文件和未跟踪源码均为零。按上面的默认档命令在独立干净检出重建，与首次实测树按文件逐字节比较。额外验证：

```sh
python3 "$H/compare.py" "$FIRST/build" "$PWD/build"
python3 "$H/fixture.py" "$PWD" "$T/rebuilt" --package-only
for l in A B; do
  for f in kernel.base kernel.sealed installed-root.v1 root.plan early.img system.manifest seal.txt system.plan; do
    cmp "$T/rebuilt/$l/$f" "$T/default/$l/$f"
  done
  (cd "$T/default/$l" && sha256sum -c checksums.txt)
done
```

`FIRST` 为初次实测源码目录。`kernel.base` 全部 556032 B 和六个 PE 节的原始字节、虚拟/文件位置及长度完全相同，`.data` 原始 60928 B，SHA256 `274712828874dd8d31df3993df593b1b094919c66ee6614a1bea8b3a18e38c6d`，`.rdata` 原始 94208 B，SHA256 `6307e0d3f19c01b9c7d43c5d8689709ac80f4dd4daf9b33a06dde236b425cc0b`。`early.img`、资源、五程序和两套封装的逐字节比较也全部通过。初次在已添加 `/etc/motd`、`/home` 等普通运行期资料的目录上直接做 `verify-system` 失败：`mrd-installed-root: root: unexpected entry`。这一目录不是严格系统包；保留原件，在新目录从新构建的正式清单重新生成 8 项程序及资源、8 项目录和自身清单，A/B 分别独立通过 `check-system`、`seal`、`verify-system`，并在原混合目录确认两种布局都继续拒绝额外条目。没有放宽包验证，没有重刻 ISO；原两盘、两 ISO 摘要复核不变。

### 原始日志 SHA256

前四个是迭代编译失败，`rebase-verify.log` 为首次混合目录核对的失败前标准输出（错误见上，`rebase-package.log` 含同错复现及干净包通过）；其余为通过的构建、环境和检查。不附全量日志、原始镜像、缓存或验证包。

```text
978703f1c7d487b7953f9ff346d1e572ffa5d23bf3ba878faa4fb6bb6917a938  pre.log
5ac9f3d7fedb2301210915c7a12a9c1ba3ff4696c004a92b17c38598858fd2bc  pre-bare.log
689874000061b99cafb7aeec52f1594936662ac24d09fdc7fe876da237693c9f  broker.log
63f202101eaac3d146b3ff999372fce3d33b0187156ab0a63e0000eb18f21ba6  h1.log
ecc61240cd2af04013981cb4b4f9b5c78b9c775fb502810a279a664c416c1bc9  pre-fixed.log
eb85ff06cb763d2f338a11cae36dbcf11f6c005e7908dcd7497a9568ec1cd6ba  pre-host.log
65015abc115f2ce11f652cc5701014e67e092660bb1095de4262e5b1dc07df09  broker-fixed.log
aac3b8eeaf308c614bd6e00ec24568663de9a7836b68d995648fa369fd6ed68f  check2.log
e5fa95864349c037a5b6dacb1bba77d8c6c9fadd9e96fb01ebe36b92a37ec2f3  next-default.log
a8898a40885b4283db6f41dcea32ee96715e34da1ed2bc61e93c777677e1815b  fixtures-1.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  h2.log
21b809501cb2ce0652938333ad41a0d7a9d62d44e0fcecda5b8ccecc78398e26  h2a.log
da03ca1173681d6ebe62180cdbb6015680131ce17053df47f5fde64b345ad128  next-broker.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  h3.log
b746ccc4e67e98b9e9ecb25dba8f0aa144066ef0bd2c459f63ffa1d0c95c1797  h3a.log
019f4284dd4016be458be6e7e0562f9e559e8f5bafd9cb7c18cc214772966d3d  broker-3.log
795286e69da46de1638c8c8c780a0aece8fd758535c1c7bbe670218ec1619898  broker-3-summary.log
beaace68dfde39dc5de3f3c0a0822dc6af3363e6dd6c63f56b71891efd9c02b9  fixtures-broker.log
353e3297c796037ef7e182ceb5599f7b6a96bd57a0f2f363002402f2d075aeb9  suite1.log
33e2c6b50f3c654c02268aa0238440fdf6a9e2a8607e38adc528be7d73ecbd52  host-versions.log
833a90a02ba9e01f211ebd1cc7fb3be3f98ad20251814ba5b481526a24e57388  profile-service.log
e342e5a23a58d12dac9bf8320e0f47d13cb2359e510ebdf1e0307f3c65c0dcfb  profile-service-summary.log
8dbbac3c3ca8e2e1c11775b5307c0df4a3a67301f80f441c08d13a0dd2fe007f  final-broker.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  final-host-gcc-build.log
f03cd87dc7f594051e3227e45468bb5b6bfd5ca2143ae2e6ead0bb15a4bae770  final-host-gcc.log
9b17933bfeb5afba90ed83f0825a6f0897fb0d67280546021a8b12b2ec4b7018  final-host-clang-build.log
f03cd87dc7f594051e3227e45468bb5b6bfd5ca2143ae2e6ead0bb15a4bae770  final-host-clang.log
4ac7824bcaae51bdd532133828d5608556e0328f720287f877105d7ac40d0751  profile-default.log
29d64f1630fd08ac36701d137313a789faae160b2aac44643f26f7098b01bc0c  profile-default-summary.log
f7f72ebf6923eeaa4913d1b905e793367203ca16ac48832d8c3f222d6f917fd9  final-default.log
46870f8492c0ef9a00d705a3227018e94d9fdef38d10b9816c4148512ae2f9ac  final-default-host.log
2848a67e14542aa24167261ea8dc4df90a73303ee63fea54f343b9594cefc91a  final-isolation.log
7431e41158323a36c6c0c78ff983c72e3de31ff6b7688f45919312017b7a7d5a  final-default-iso.log
137dbce73be0a47069b30a18ffc0f63a5795b46467ecf56327455ef7badedc9e  negative-current.log
b2a5ec5def9085098d5cc9b2d5d03ced0bb6792822c001be2ae673e71df7eedb  final-negative-host.log
3dbfcdcfe4a5af0bcf83e1ac3eace568816482e5bfa2ed752052bd8a5a81b55e  replay-gcc.log
3dbfcdcfe4a5af0bcf83e1ac3eace568816482e5bfa2ed752052bd8a5a81b55e  replay-clang.log
27496c665adfa6edf7cfbfea22f617c25e33bf3a892495a6edabb9944b4d0781  rebase-changes.log
3b4820ba78d5c8e4c199418dd2f872f13d521403ffca6f1af9441be535a1deeb  rebase-default.log
29d64f1630fd08ac36701d137313a789faae160b2aac44643f26f7098b01bc0c  rebase-default-summary.log
62347980fc5c822b0ab624a6678717d8fcdbebcd13b46076b1d5fedbde6c1630  rebase-verify.log
ce3f968d4fec5ea4321e46b3556775898cc014c0306fca25e67f91954dfdeee5  rebase-package.log
```

## 四次真实来宾：真实根卷挂载与设备查询

隔离 QEMU q35、单核 TCG；两种布局分别由 SeaBIOS 和 OVMF 启动。单一 64 MiB 人工 GPT/ext4 数据盘仅经只读传统 Virtio 接入，不联网；启动光盘、数据盘及其前后摘要逐项确认，无写入或刷盘。来宾执行只读检查后停等，模拟器按 QMP 退出。最终受测树 7220aebfd948ddd34bc0afd285e6553f9c8db400。

| 布局 | 固件 | 光盘读字节 | 数据盘读字节 | 写/操作/刷盘 |
| --- | --- | ---: | ---: | --- |
| A | bios | 583680 | 8206336 | 0/0/0 |
| A | uefi | 708608 | 8206336 | 0/0/0 |
| B | bios | 583680 | 12520448 | 0/0/0 |
| B | uefi | 708608 | 12520448 | 0/0/0 |

五个角色均为本次真实构建的静态程序而非惰性文本。来宾从已发布的真实 ROOT 读取它们，逐一校验清单、ELF 计划和各自独立构建摘要；init 为 8,009 B / 2 段 / 2 页。四组均无缺项提示，也没有服务授权或用户程序运行。关键串口摘录：

```text
INSTALLED: ROOT /sbin/init build matched; bytes=8009 loads=2 pages=2
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: storage queries checked: mounts and device; no process delivery
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

| 全量记录 | SHA-256 |
| --- | --- |
| A-bios serial.log | `3276b3b3218579047bf6ae388200a5b9955b42133cd031d6ad20ee23d906d9ba` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `339109d1a05b51ef7927eb0e393761d6418937eecf6b1b25c6a90be5e205295b` |
| A-bios screen.png | `48df5c6a1c6cc0a561b6fefdf7c7a43fce6b2718a5f4d9becee38f6b142391ed` |
| A-bios results.json | `5d73da9167d5cbeb0adb46bbfd664b614ff281f909389329c866a7a79af7c917` |
| A-uefi serial.log | `cb3bce72c0ea4355b60e9dd6ec00d875959e0d30e2fad77a2d87c72ed87f9142` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `62c59c969bd2ff6b7479a0f2da0f1a2131ed62582fd7283a1f9726f316a68c53` |
| A-uefi screen.png | `1b58df50bdbe1a1ef445a4302b2c7efa8b6e39c46c5a3e2a780ff6936a43e0b9` |
| A-uefi results.json | `bcd65c14859fcadfed7d939d2ad5f72bb404ae856549c5c1405739d37962e90b` |
| B-bios serial.log | `cb2787c6be71f7ff67e54593b65c864f49ca0e9207be5cd086c1af01d31e7756` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `036f2a0411594262f90fc6414e106a35efc3ea92dc2b157fe5d754eda0cc50c5` |
| B-bios screen.png | `95fe89a88a8b15d8d26cc17367d3d632ea49a9652e0a6f579502260bc9506821` |
| B-bios results.json | `5bf0ee001077f4f5b4a5502cc1faca10019f060503e4dfa5d97fe97f26c1605c` |
| B-uefi serial.log | `53862b7bb074682bf9495b5a9e963dd4f8d075244bbfa3f9e31bb9ee1e4d0919` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `3ddcb90bfebe72f84ed81efeac14e219402211bd9f084f6929fb5bb354ef5d20` |
| B-uefi screen.png | `108c3b04bcb4621f880ffb508164eacde679f27fe1b0ec9e9662312c388e5d11` |
| B-uefi results.json | `6d50cf3d0f417a1a97d0db2a3b59160c6d13ff492aab440fe326893ffaddcb45` |
| installed-storage-query-preflight.log | `823569fab650438b075c60e5795f148a8b9820e45906b0288451fb906b9f99e3` |
| installed-storage-query-run.log | `230b6a0659f9c7712744e3138a752ca4b5208d8296135a02f9e52760f2913b8f` |
| installed-storage-query-smoke.py | `1704695f027e58dcf9fd0581f04d9c1530c7ac2ee451e5642aa6bcdf28614662` |

没有执行 init、服务、普通登录、Shell 或持久文件写入；只读存储查询不等于向普通进程发放服务权限。代表性 PNG 私下交付，公开记录不含任一镜像或全量日志。
