# 3A-4：单盘已发布只读 ROOT 的默认配置快照（宿主）

2026-12-27 17:48–18:05 UTC（北京时间 12 月 28 日凌晨）。基线 `908fae699b862dc7e278dcc424115bb2dd1a15c3`；实际受测源码树 `fb85b8814f9973b64cffcb348148faff4d87789d`，8 个变更文件在独立构建目录逐字节复核。对应主仓提交 `146186455636da75510cf367917a114aceaf9cee`，与受测源码树一致。

**范围：**独立部署档 `INSTALLED_DEFAULTS=1`，默认为 0。来自已发布 ROOT 上固定的 `/etc/meridian/defaults.conf`，用原查找同一次读全并成功关闭的字节，不重复读盘。只向串行 BSP 返回按值副本；没有 mrdsh 查询或用户态 `hostname`。无 QEMU、无加速、无截图。未核验硬盘引导、服务、登录、账户、实际会话、原生程序或持久保存；不据此勾选路线图。

## 构建与对照

Linux x86-64 容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2、e2fsprogs 1.47.2；固定工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Make 校验。仓外脚本及日志只保留哈希和结论。

- 同目录按 0→1→0→1 执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 INSTALLED_DEFAULTS=$mode all build/live/BOOTX64.EFI installed-root-base installed-root-programs check`，各轮五个宿主程序和 23 个 Python 用例通过。Python 启动脚本测试不是虚拟机实测。相同档位 template 两次逐字节一致；切换时普通 PE、Live、BIOS、early.img、mrdsh 不变。错值 2、EXT4_PROBE=0、EARLY_ELF=0、EARLY_RUN=1 四组负测均被 Make 拒绝。
- 另在干净目录 `make INSTALLED_DEFAULTS=1 CONFIG_SNAPSHOT=0 installed-root-base check`（同上固定构建参数）通过，链接图两项 ROOT 查询均在、维护快照查询不在。
- 关闭态 556032 B `0212ff7842d83283a802019ffcf3b657dd6fe9d62c85a805e58e91f70a31a081`；开启态 558592 B `0e71120784e72231fc8c2c781e871e2fbf3840539f74549c840d4c5d24a28785`。开启档的两项查询均未进入关闭档链接图。
- **与修改前基线相比不是二进制完全一致。** 独立解析 DOS/PE32+ 节、调试目录和 RSDS，核对链接符号与独立 POSIX `cksum`。普通 PE 及关闭态 template 各仅 8 B CodeView ID 变化，起点分别 446812、486352。Live 1018368 B，仅 20 B 变化：外层 ID 8 B（988584），内嵌普通 PE 同样的 ID 8 B（461684+446812），以及 4 B 校验值（988532，2142677953→2120624003）。BIOS 从 16896 起内嵌普通 PE，替回旧 PE 可复原完整旧 SHA。三份 .text 逐字节一致，其 SHA-256 分别为：
  - 普通 `704eed30579431ab63c02a71fd950297e34633958c59a0e4b7510ae2f67ff592`
  - 关闭态部署 `797526be0b8f989b3e0d20990bb829515c0da9e7c50debc32f70f27dbcd9c4a4`
  - Live `8b9b0be7fff83e5db57979e585fa8bf19fe925b5c2bb1f98c63d10a435681704`

## 实际卷字节与宿主边界

1. 仅用公开构建产物和合成计划生成临时格式夹具。运行本次构建的 `mrd-installed-programs manifest / pack / check-system` 三项，原始默认配置对应清单 1680 B `1c48f6c1c74bce17a0609825e9f469b20e056bd09c411fc895236b61d6aec8a7`。**无独立生产批准、无 seal、无凭据，不是可部署密封启动件。** 不在宿主执行目标 ELF。
2. 仓外 `media.py` 用 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum`、`debugfs` 写入私有 4 MiB 普通文件，逐个核对连续块与完整字节，`e2fsck -f -n` 通过后只读。A 的 /home 在根卷；B 为同一合成磁盘的独立 HOME，另加内容像配置、但名字不同的 motd。
3. `compile.sh` 链接实际 ext4 检查/挂载、部署读端、VFS、启动观察和 config.rs；设备清单、块传输、模块获取/归还和调度上下文用宿主适配，故障点由宿主注入，不模拟登录。编译器分别 GCC -O2+UBSan 和 Clang -Oz。执行 `matrix.sh`、`variants.sh`，每档 70+8=78 场景通过。合计 12 次发布、28 次只保留可读存储视图但配置无值、116 次拒绝观察。每次成功后连续 1000 次查询未增加分区访问或读块；忙、非服务上下文、旧代次及解绑后均无值。
4. 另拷贝独立暂存树，仅替换测试用 defaults.conf，逐份重建严格工具并复核 kernel.base 不变；乱序 qa-root-42/zh-CN、63 字节数字标签/zh-TW 均按实卷返回；尾连字符及文本超限均不发布。旧维护项固定为不同的测试值，所有结果前后比对原代次和完整快照。短读、关闭、归还失败后立即及停止后分别断言 ROOT 无值、维护值仍可读。
5. `parser.sh` 每种编译器对原版与共用解析器作 81990 个逐状态和输出字节对照，另做 1072973 次 C 标签与现有 Rust 发布校验对照，拒绝均保留旧代次。

关键节选：

```
PASS A close namespace=0 snapshot=0 VFS=1/1 file-opens=1 visits=6 blk=623+0 maintenance=before+after-same post-stop=empty
PASS A release namespace=0 snapshot=0 VFS=1/1 file-opens=2 visits=8 blk=711+0 maintenance=before+after-same post-stop=empty
PASS B ok namespace=1 snapshot=1 VFS=2/2 file-opens=2 visits=15 blk=819+315 maintenance=before+after-same post-stop=empty
PASS old-to-shared-parser=81990 accepted-by-parser=7948 Rust-vs-C-host=1072973 rejected-revision-preserved
```

## 失败及修正

- 首次构建的伪目标排在源文件前，Clang 报 `no such file or directory: 'mrd-program-force'`。调整依赖顺序后按两个方向反复切档通过。试版把读缓冲移到调用层导致关闭态部署代码差异，改回原有局部缓冲后仅余调试标识差异。
- 初版宿主夹具过早触发读错，`immutable ROOT or HOME not prepared`，未到预期读取步骤。将注入点移到发布后的目标访问，保留部署原拒绝。
- 重建时一次过早编译夹具，五个构建输入尚未就绪，原校验报 `E0080: assertion failed: hex.len() == 64`。补充宿主输入存在检查并按序重跑，未放宽生产校验。早期试版结果不叠加进最终样本数。

日志清单 `LOG-SHA256SUMS`（41 项）SHA-256 `2ceabbdaa284567d29978e97c0bc3c02ccbe38d9a7eaa32dcb932743dd3b916b`；宿主夹具清单 `QA-SHA256SUMS` SHA-256 `61c51773b4595f7bad990002123a8fb73ce1a6272b203f2ac4c4e7db0eaee26d`。不存可再生二进制、卷、原始全量日志或打包件。

另从提交树以同固定版本及 `INSTALLED_DEFAULTS=1` 独立执行 `installed-root-base check`，空模板 SHA-256 与上表一致，5 个 C 宿主程序与 23 个 Python 用例通过（全量运转日志 SHA-256 `495f439abcbaef290ba6d05d25470a58a56a7b677ba7ea6acbd5d33a3bd43eca`）。原始测试日志清单及夹具哈希清单分别按所属目录逐项核对通过。初次误在清单所在目录查找相对日志路径，未执行测试；改到日志目录后校验通过。未运行来宾。
