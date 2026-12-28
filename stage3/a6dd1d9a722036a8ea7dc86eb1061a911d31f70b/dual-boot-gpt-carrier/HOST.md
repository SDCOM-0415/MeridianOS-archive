# 3A-3 同盘双固件小盘：宿主范围

2026-12-28，主仓 `a6dd1d9a722036a8ea7dc86eb1061a911d31f70b`，树 `1b088ec3b50efdb9cc651b6114e4884b4b30d98f`，基线 `0961bfcf4b98d99277df2337fef717b9f9cd6dd7`。Linux x86-64 非特权容器，仅普通文件，无虚拟机、挂载或物理设备。Rust 1.85.1、Clang/LLD 19.1.7、NASM 2.16.03、Python 3.13.5、mtools 4.0.48。测试工具按主仓 Makefile 逐项校验，存档版本 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 未改。

**证据边界。** 严格接收器按正式构建规则编译；未提供部署计划、封存 PE、凭据或服务授权。仅将公开普通维护 EFI 和惰性 ext4 卷交给宿主载体层，不执行正式接收流程。未核准部署，未断言切根、服务就绪、账号或登录。固件冷启动及其失败记录单列；本页不重复附图。

## 复现

从主仓干净检出运行，须能读取上述基线及其父提交。令 `T` 指向本记录的 [tests](tests/) 目录绝对路径。需要系统构建工具链（包括两个目标 core）。`E2` 为可信私有目录中已校验、由测试用户解包的 Debian amd64 e2fsprogs、libext2fs2t64、libss2 1.47.2-3+b12；测试脚本再次检查工具、配置与库的逐文件 SHA-256。**只在临时测试副本**中适配工具路径、私有库及属主；未放宽主仓配置或生产接收器，不证明本容器已安装符合生产要求的宿主工具。

```sh
export VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 LC_ALL=C TZ=UTC
umask 077
bash "$T/build.sh"
python3 "$T/config.py"
python3 "$T/options.py"
python3 "$T/publication.py" "$E2"
```

- `make -j2 all check`：5 个宿主 C 测试程序、23 个 Python 测试通过；其中固件选择测试是单元测试，不启动 QEMU。双固件开关缺少 ROOT 开关、开关值为 2 均拒绝。严格工具依次关闭、仅 UEFI、双固件、双固件、仅 UEFI、关闭，同档工具逐字节相同，6 次内核模板不变。双档工具 SHA-256 `37354578ceb75980ca0f18ab365a1e08769f2a701e8a7416c98a50b876920cc2`。
- 新旧汇编对照的 12 个既有组合（含 CD、USB、安装和升级槽、可选 Live 资源）逐字节一致，14 个互斥或非法组合拒绝。仅检查 NASM 扇区上限时 1、2015 接受，0、2016、2048 拒绝，不当作真实 PE。原选项解析器单独抽取编译，两档各拒绝 60 个无效参数组；未构造有效凭据。
- `kernel.base` 559104 B，SHA-256 `e54c7eb1d8215d4aa32a5191365ac6761a86bc79f877d2408945f04b27466bb3`，只核对零槽、复制表和边界，不写入任何整盘。拒绝 2 个模板错配、136 次 EDD/复制指令单字节差异、9 个区间、7 个长度和 14 个 PE 字段异常。CRC32 只用于意外损坏检测，不是签名或 Secure Boot。
- 制备端 `materialize` 四组合（A/B × 仅 UEFI/双固件）分别重建惰性文件系统、独占发布单个 0400 单链接普通文件；`e2fsck -fn`、逐区回读和 `mcopy` 核对通过，拒绝覆盖。已有输出/暂存、布局混用、重复身份及不当 HOME 权限 8 组拒绝。每份双档盘仅在内存中检查 20 个引导区/间隙/正文差异、24 个 GPT/FAT/正文差异、2 个截断和 2 个双 FAT 同步错误，均拒绝；不修改原盘、不执行损坏内容。

## 交给固件测试的具体样本

这两份盘另取前次已核验的 B 维护样本（主仓 `ab71a8bf175e3ee402960b7749854b0ace9d9b87`，原盘 SHA-256 `172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082`）的两段 ext4 原字节；不复用其引导、ESP 或 EFI。ROOT 只有示例文本及空的 `/root`、`/home`；B 独立 HOME 仅有点项。仅保有相同合成样本时可按下列命令精确比对；没有旧文件时用上面的独立制备测试，重新格式化的卷元数据及整盘 SHA 可不同。

```sh
out=$(mktemp -d)
python3 "$T/host.py" "$PWD" "$inert_b" "$out"
python3 "$T/uefi.py" "$inert_b" "$out"
```

- 同一普通维护 PE：476672 B，SHA-256 `16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4`，不含 `.mrdroot`。LBA 4131 起连续 931 扇区，EDD 取回与 FAT32 路径取回完全相同；复制 6 段，入口 `0x2151d0`。一级模板 440 B，二级 16384 B；盘内二级 CRC32 `39549cd3`，PE CRC32 `d0ad5206`。
- A：134217728 B，SHA-256 `08516897906fcf0696917aca9f01629387c6b73233ea596054b65048f21b5cad`。B：201326592 B，SHA-256 `3ed5bd831885e1a04f282dcefa56fc91279c7b0b6c4225697fe3573784a4527d`。首次样本源于 `5e58bc325d3d22867be6beae82a3f5c03086d634` 上的代码树 `8c79e0aca1401ce25ee03428c77e160a0860e8ed`。转为私有只读稀疏副本前后哈希一致；基于新 main 的最终树重新构建并逐字节比较，两个输出都与交给固件测试的副本相同。
- 同样的输入分别交给基线和当前 UEFI 制备/回读，两版 UEFI 输出 A/B 分别相同。分别对照同布局双档盘，**只有**保护 MBR 字节 0–439 和 LBA 64–95 允许不同；其余全部字节，包括原单一非活动保护表项、34/35、主备 GPT、ESP、ROOT 和可选 HOME，均相同。

## 失败与原始日志摘要

首次独占测试错把编译临时目录当作空工作区，目录项断言 `11 != 1`。改为每例新建独占目录后复测通过。首次旧档对照夹具留下未使用的 `mut`，编译被 `-D warnings` 拒绝；只修正夹具后通过，未修改主仓或降低警告级别。以下为各完整原始日志 SHA-256；不存镜像、全量日志、临时输出或打包文件。

```text
e15e97905d933815fb85dc31270835624df4e337d9062a57b205662efb8aaae8 preflight 初版通过
1f4674567c7a08dfd30b3803b0752d9dbde7dd00fd7f47d7c69ab05884920509 host-full 初版通过
00bb963da2605239ab7f919de51ccd36ea1c6f001a5834967a94af6be7eacff5 dual-build 初版通过
f7ee2dfc8dfec6e46f23df24205ecdcacd1628147ceb5221ed1d5826cd1865de fixture 初版通过
bab1e4c57f33ee63ff8a3d7c0903705cfefe9e709d0a17dc55d6217b8eb3503b sparse 初版通过
caabbacfe77f4b8af971a23887f07ef5f8b4723f66c7afc8d26b37824d94b78d matrix 初版通过
20668202c6bdc50df0dd137934ac3f853537300d3e21e19b3cc76e93ace6361a final-build 最终版通过
19a7871e483c10cc59f19cbfce5e3537b0e46c46bc87ad81cbc8ac2692d42291 final-config 最终版通过
6545e6e41bcb86d3b0961bcb0e839896162b4ac409b7fc44d61cc5c2e73d6e6b final-options 最终版通过
7a102927707769a18a266a98e4a1d762db873203032fbe409ed9328c0850b907 final-publication 最终版通过
124f70a9e43bcb822e12de218899ef1cbd4c9b30fb57ce4185bde6091ab7b6ea final-fixture 最终版通过
bd45db42fb1a09095bf1d518750ef0c4872ddc97a1a41e26dc789d3dd3f0de21 uefi-replay 最终版通过
1430aa465b2de7d375b155b622969c7fb8065e216c71b96314a61897f9e9492a publication 夹具失败
43c53d4b84f322f4b41d332426e266dff5e96bc24aac60a799b72285667f2695 final-uefi 夹具失败
```
