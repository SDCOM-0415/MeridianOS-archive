# S3-BOOT / S3-DISK：布局 A 的普通文件镜像制备与独立回读

2026-12-28。主仓基线 `116cca772ad7fd148b22b9668f27565d6ac04ae0`，实测候选树 `544046039a3d643e11d2e81d396c68465fb0dc3d`。独立 Debian 13 x86-64 宿主容器，非特权用户；Rust 1.85.1、Clang 19.1.7、GCC 14.2.0、Python 3.13.5。仅宿主，没有 QEMU、加速或界面截图。

结论：**合成普通文本的写入、e2fsck、内核同源读回复核、独占发布和失败回滚通过**；未使用部署计划、交付凭据、已封装内核或系统清单，未验证真实 `verify-system … --root-image` 成功路径。未挂载文件系统、访问设备、格式化现有介质或运行目标程序。没有 GPT、PARTUUID、独立 HOME 制备、双固件启动、服务、登录或写盘验收。不改变路线图状态。

## 测试边界

- 生产候选只给编译时显式开启的严格接收端增加末尾选项，并要求本人独占的 0700 工作目录。接收方已有的各项核对通过后，才将**原缓冲区**和预定文件系统 UUID 交给生产者；这是源码复核和构建结论，不是实际批准链的成功证据。布局 B 直接拒绝，在写端的独立分支测试中未创建任何文件。仅成功退出且无暂存遗留才可接收；硬链接发布不是崩溃恢复协议。
- 正式档将命令和配置固定到可信系统安装，清除子进程继承环境，拒绝非 root 属主、set-ID、组或其他人可写、链接及非普通文件。本容器未系统安装 e2fsprogs，且 `/usr/bin/sha256sum` 的映射属主为 65534；未经调整的正式摘要入口在这里如预期拒绝。没有更改系统安装、增加正式档路径开关或放宽正式检查。
- 合成测试仅在独立测试副本中，把工具定位及属主检查适配至此前经 Debian 签名软件包索引验证、同用户独占的 e2fsprogs 1.47.2-3+b12 解包前缀，以及系统 GNU `sha256sum` 的临时副本。格式化配置是软件包原件 SHA-256 `c998d64f9b58c2235186f8ee75ba602d1fdb2991d94695fd687ab0e8096b6727`。纯本地调用，无下载、提权或挂载。`abc` 的摘要逐字节符合 GNU 标准输出。
- 主实验仅模拟成员形状：固定的 10 个目录、9 或 10 个无害字母文本，文件长 1–65536 字节，文件名非真实角色名。两档用 Rust O2 和 Oz 分别编译写端和项目实际 ext4 读端，均开启溢出检查。每个输出均是从零开始新建的 64 MiB 普通文件，临时文件和结果只在隔离样本目录中生成。没有导入存量镜像、分区数据或密钥。

## 关键结果

每档下列结果一致；条数是目标树成员数，不是引导次数。成功样本独立核对 UUID、所有目录及文件、0:0 属主、精确模式和正文、非重叠已分配区间及单组 4 KiB/4096 inode 的卷几何，发布后只有 0400、单链接的 `root.ext4`，无暂存目录。每份输出另逐项改变期望模式、名称或删去成员，逐份改变期望正文首字节，逐字节改变 16 字节预期 UUID，或缩短读回数据一字节，全部拒绝。

```text
checksum=abc link-occupied=kept cleanup-error=rollback sync-error=rollback
fresh valid filesystem over-budget=550 limit=512 rejected after fsck
members=19 blocks=321 readback=exact private-mode=0400 independent-id=16 modes=19 names=19 missing=19 payload=9
members=20 blocks=323 readback=exact private-mode=0400 independent-id=16 modes=20 names=20 missing=20 payload=10
```

- 另建 18 个 64 KiB 普通文本和两个目录，分配 550 块；通用 `e2fsck -fn` 通过，实际独立检查拒绝超出 512 块预算，未发布。全零文本导致稀疏文件、错误的 `/home` 模式、正文过大、缺少正文、B、非私有工作目录也拒绝。没有修改格式或读端来迁就稀疏文件。
- 既存目标及既存暂存文件原样保留。只在测试副本中插入普通 I/O 条件：链接前目标名已被占用，不覆盖；本次暂存目录含额外文件导致目录清理失败，只撤回本次目标并保留额外文件；模拟工作目录同步错误，撤回本次目标并返回错误。无并发、断电或崩溃测试。
- 11 个纯选项分类断言仅用占位符，四组构建的通用/严格工具各 12 次缺失或无效参数（共 96 次）均返回 1，标准错误标明实际工具名，标准输出为空，未创建文件。Make 配置取空、`2`、`01` 均拒绝。`--target-layout` 与 `--root-image` 互斥。未据此声称成功执行获批交付。
- `INSTALLED_COMMAND` 为 0/1 时均先开启再关闭 `INSTALLED_ROOT_IMAGE`，四档未密封 `kernel.base`、通用工具，以及关闭回切的两个严格工具均与相应基线逐字节相同。另从干净基线和候选各执行一次 `all check`：每次 5 个宿主测试程序和 23 个 Python 测试均通过。逐字节比对 UEFI、BIOS、early、Virtio 样本、kernel.pdb 和 5 个测试程序，10 件一致；并非固件实际启动结果。

## 复跑

构建缓存仅用主仓固定的存档工具提交和逐文件校验；使用匹配的 Rust 宿主、UEFI 和 none 目标。分别从基线和候选源码构建。`command` 为 0 或 1，基线无镜像生产者，候选每次先取 `image=1`，再取 `image=0`。各组的严格与通用可执行文件复制到独立临时目录 `$matrix/src-$command-$image/`，不放任何部署输入。`$out` 和 `$guard` 为两个空的私有临时目录；`$tools` 只指定上述已核验的非特权解包前缀（`usr/sbin`、`usr/lib/x86_64-linux-gnu`、`etc/mke2fs.conf`），宿主需有 libarchive。测试脚本不得用于制备部署件。

```sh
export SOURCE_DATE_EPOCH=1798050328
make -j3 REPRODUCIBLE=1 all check
make -j3 REPRODUCIBLE=1 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 \
  INSTALLED_COMMAND="$command" INSTALLED_ROOT_IMAGE="$image" installed-root-programs installed-root-tool
bash host.sh "$src" "$out" "$tools"
bash guards.sh "$src" "$guard"
python3 cli.py "$matrix"
```

## 全量日志摘要

每行是结论及完整日志 SHA-256。只保留关键结果，不附镜像、中间包、完整日志或临时路径。

- 最终合成读写两档均通过：`595d6945f307927404ab66361154bf8369918f53bf5ecc05428800dbd3733b85`。
- 选项及正式工具属主拒绝通过：`c11f6a4fc5b6b9665a4d719d67e5226cef2a384741a5cfd803ce3e786bc998da`；96 次 CLI 负测通过：`75fb9ea5d399eacc2485c64b753130c300bd8f970547504f3ac881ce988c7db4`；三次非法开关均拒绝，输出一致：`26758f262edbd69940a8c48111d32766a689d6afe0655f2f8d69c84cf7200638`。
- 四档回切对照通过：`47845b7542e6bba86164fd93576d6cee51438e1b378a8c90218d7a75947f03d0`。基线 0/1 构建通过：`052e1379ea74c543d6d6a3e75591a1a05def20617d12b1280b6aab5b87e655bd`、`d4155ef082089a1fcd83bcf631213b1c800c6f123d2b0073fa804f3bd01e7463`。
- 候选（命令、镜像）11/10/01/00 构建均通过：`d59393ecb63bd18fb262744a973b9fd99d2b2ca4da8b451685474d9ff5ddd3dc`、`f1f8b80b2fddfe0f562219db2a8c9866ee6467ebd2895db02a5ffee18b0fc275`、`598df05ed8723ab302775c7be1225fb027fe66725dd2a323767dedeb01637507`、`42353be676ec05b45e7d156098d460061ffefd9b4e729dc72905844ead3872af`。
- 干净默认构建及测试均通过：基线 `b1deaa731aa3f22de319068e9d9b90ef74067b2db27c313c0a0348038052bdd5`、候选 `f02ab9d3c05088240510d661596e0064a326cf0f4c5479bdf552e677d63a49ff`，10 件对照通过 `cb05cc501a92cc571eeddb7ab193fa9d4a90486e7c532df6a7a8fa9744f0598f`。
- 前期探索：全零数据形成稀疏区 `53ca0d53c20c240942013b97718fdc9ca6330c5e96f8be02d6743890d8d66960`；基础合成、故障回滚、预算对照三轮通过，先前仅读写包装分档而读端未分档，以上述最终重跑为准：`aa00b53519bf60df1cfdd6ab2ecbb46e5bc7ab421d82a99aed1f589b6794dac9`、`bc50f7908940b96179bbbecf57c303aee1509fd09c8cfb36fde0f1809d58c451`、`88a98b06e971fcd5c1737078185da6c36d62a4f5cb272508418ddfdf35a70695`。
- 未采用轮次：早期回切因 Rust 源位置或控制流变化不再逐字节一致，构建日志 `fc2f44501fd5a0d8637b12810ca12ebd5538d9f721a41d6701ed884a283575a4`、`d5cf2886ed4db40805a1d12b0d7b463c979170a30813501489b045e8e8080503`、`693d2d86eace9ec3b2e41586c14b6dd57369900caf18d0d2e356aa31a10ffd4e`、`8129b5833ee90ad28d9ce676a9a59ff23357f79dd913050c928e64b38e77b441`。最终通过保留未开启分支及原有校验位置恢复逐字节一致。调试时清理错误类型推断失败（`E0282`）`8aaaa59d3c3774b277ada3e17437e3b6f5345e320da3db98cd3871ff8e1c01b4`，已加显式返回类型；一次抽取局部构建命令缺少 `MERIDIAN_NATIVE_CLOCK`，日志 `bc842bc3a0e9a54a439df74b054bf36123185c8418c86f7c26f53756f2104eac`，已弃用片段并重跑标准 Make 目标。

实测候选树对应主仓提交 `b7abc75a7b02636dcf9f4b75592a3fe4efe362a8`，已核对 main。

## 集成侧独立复核

从冻结补丁新建检出，校验补丁 SHA-256、Git 树和暂存区差异。再次运行宿主写入、独立读回和清理矩阵，O2、Oz 各 2/2；其中独立增加一项只将以前公开源码构建的 ELF、默认配置、许可证和资源包**当成惰性字节**，使用普通示例路径和 1680 B 合成文本，不使用任何实际部署清单、计划、授权、封存件或来宾执行。普通输入使用 300 个已分配块，含前台程序字节时 302，两个宿主档均按实际内核解析路径读回全部字节、元数据和位图。没有 4 KiB 全零数据块出现在该批样本正文；不是在承诺接受所有未来程序、不验证程序行为，也不以样本代替生产入口的正向验收。

- 独立实验全量日志 SHA-256：`b175bf311256413b24abcca103ec3d6ac49c04e85517c2d975eb5875902aa88d`。
- 默认 `make all check` 通过（5 个宿主测试程序、23 个 Python 测试）。完整日志 SHA-256：`00d2c2c2bff08a98631b0f09d0b9a1fe2728c9ec0b74fe642285e26ac4a31e37`。Python 检查日志含模拟启动器输出，不是真实 QEMU。
- `INSTALLED_COMMAND=1` 前台档在同构建目录从 0→1→0，开关前后通用宿主工具、未封存模板不变，严格工具回切恢复。开档构建日志 SHA-256 `08690b6287ffe26d3a27506806f2ace7be83070f642a580eb7c1f2b6dead9468`，回切日志 SHA-256 `2d28b8a2cee22f38a0795aeeedba0f373dcf670a351edf45bad22d190e98bcfe`。
- 集成环境实查 `/usr/bin/sha256sum` 的宿主映射属主为 65534，标准 `/usr/sbin/mke2fs` 与 `/etc/mke2fs.conf` 未安装。正式生产正向路径未运行；不放松受信安装前提。
