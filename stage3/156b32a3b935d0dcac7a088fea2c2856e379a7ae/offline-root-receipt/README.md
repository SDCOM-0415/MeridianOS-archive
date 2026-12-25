# 根目录资料接收：先核对版本，逐项定位差异

2026-12-25 UTC。对应主仓 `156b32a3b935d0dcac7a088fea2c2856e379a7ae`。独立验证基线 `c9e0a0de62f522ec37877a5468a8db49976e0755`（tree `d87cd98aa5eb874575d6ba9e5c751617b2b3d51d`），仅变更 `src/resources/resources.mk`、`BUILD.md` 时为 `910003aa1510c58015e505177d9b932a9635d4a3`。另有独立设计提案，不参与构建；合并提案的树为 `7078eafe6294b268720b868ab693dd0fca7e4c9c`。若正式提交基线已变，整合结果另记。

x86-64 Linux 容器，GNU Make 4.4.1、GNU coreutils 9.7、GCC 14.2.0、Rust 1.85.1，C 区域、UTC、umask 077。仅宿主，不使用客机、加速或真实磁盘，没有运行截图。使用独立构建生成的预览作为预期值，未从收到的暂存目录反求版本或摘要。

## 命令与结果

在主仓根目录分别用 `dev`、`v1.2.3`、`v0000000000000000000000000000000000000000007.1.1`（48 字节）执行，`D` 是单独新建的临时目录：

```sh
nice -n19 make --no-print-directory -j1 VERSION="$v" root-layout
cp build/root-layout.tsv "$D/trusted-$v.tsv"
key=$(sha256sum < "$D/trusted-$v.tsv"); key=${key%% *}
nice -n19 make --no-print-directory -j1 VERSION="$v" root-stage
cmp "$D/trusted-$v.tsv" "build/root-stage/$key/root-layout.tsv"
VERSION="$v" ROOT_STAGE_SHA256="$key" nice -n19 make --no-print-directory -j1 root-stage-check
```

全部成功，原树的 `dev` 预览与新版逐字节一致，同键暂存重建通过。对应的预览 SHA-256：

```text
dev     508b0074262ebdef74ac10c0fd8e167dea3639042bb7d49426c3a03b6709d69f
v1.2.3  b1b9b10860e9adc7bef5c06862a27fbfc6e6f4dac5357d1442603078d8c5d6d9
48 B    c4fd8c37f4fcb05333f8dca1647d636f725cde6fa7c2948b2ee680fca7e857cc
```

基线以 `dev` 的独立预览摘要和 `VERSION=v1.2.3` 调用检查，如预期返回 2，但共调用 4 次 sha256sum（预览加三项正文），仅报 `version, layout or contents differ`。补丁仍返回 2，改为只核对预览摘要，版本不符不再检查三项正文。首次本地编辑预检遇两处相似模板时主动中止，未写源码或执行产品测试；缩小至接收端再编辑。没有把预期拒绝计作程序通过读取资料。

## 接收端对照

用临时副本在 `SHELL=/bin/sh` 和 `SHELL=/bin/bash` 分别执行 `make --no-print-directory -j1 SHELL="$shell" root-stage-check`，其余两项输入同上；宿主夹具 `nice -n19 python3 verify.py` 用临时 PATH 计数器记录 sha256sum、wc 调用后转交原 GNU 工具。两组各 1 项接受、21 项预期拒绝，共 44 项，逐例比较调用前后目录项、模式、链接数、mtime 与内容 SHA-256，全部一致，不比较 atime。关键结果（sha256sum 次数含预览本身）：

```text
intact rc=0 hashes=4 sizes=3
version rc=2 hashes=1 sizes=0 root-stage-check: preview version mismatch
bad-version-and-preview rc=2 hashes=1 sizes=0 root-stage-check: preview digest mismatch
defaults.conf-last-byte rc=2 hashes=2 sizes=1 root-stage-check: file differs: etc/meridian/defaults.conf
MERIDIAN.RSC-last-byte rc=2 hashes=3 sizes=2 root-stage-check: file differs: usr/share/meridian/MERIDIAN.RSC
LICENSE-last-byte rc=2 hashes=4 sizes=3 root-stage-check: file differs: usr/share/meridian/LICENSE
RECEIPT_PASS cases=44 good=2 expected_refusals=42 unchanged=44
```

另覆盖前导空白、49 字节版本、错误摘要、缺项、额外条目，三项依次截短和改模式，版本和正文均不匹配。另从独立预览先制作非规范向量并固定各自测试摘要：行顺序交换、末尾多换行、末尾少换行、重复记录；即使各项均匹配，最后的完整规范比较仍全部拒绝。

这不是启动清单、来源认证、持久属主验证、根卷挂载或服务运行。未覆盖并发替换、跨设备、用户身份变化、外部输入认证和断电；没有内核、固件或用户程序变更。未勾选路线图。

## SHA-256

```text
ad9400fbe97e5f9a86f70eb9189596073bfcd8e3a49026608e80ade3c7616152  baseline-produce.log
acc096848f3f1a5ac32e89065189372abd3ae4b68b9e8214d0d622447af42d98  baseline-mismatch.log
18c38c5890cf49b1ff9545db45f2b43aeecb9bde098e3c7b97d5903eb6abe705  dev-first.log
242221599dcc5f865a03b99791cb3a6b87bb4aba8363bbe7630909fcb94f8d63  produce.log
cab462f935705d2bc35fec0d6b222ab61c1e724c9f775fb1abc58c1ef1ff460f  check.log
d08b48a52e6129376a0f843549457f243d98bc40c973853cffb670d86b9b3db8  review.log
2086c1b06ba5fa8fc79ebd2177269845e0710ce15553c4b4073a27706194dbe3  verify.py
```

## 已推主仓整合复验

主仓 `156b32a3b935d0dcac7a088fea2c2856e379a7ae`，树 `09f957ab1dd74aa0fd8f884fe8ce31c9022b402d`。首次运行把 `root-layout` 和 `root-stage` 拼到一次 Make，旧入口按预期拒绝，未运行验证（`invoke root-stage alone with BUILD=build`）。改为分别执行两目标，复制独立生成的预览作为预期，再运行同一夹具。44 项检查（2 成功、42 预期拒绝）全部通过，44 项前后文件属性、内容不变。仅宿主工具，没有启动或挂载。

```text
/bin/sh intact rc=0 hashes=4 sizes=3 root-stage-check: dev 508b0074262ebdef74ac10c0fd8e167dea3639042bb7d49426c3a03b6709d69f
/bin/sh version rc=2 hashes=1 sizes=0 root-stage-check: preview version mismatch
/bin/sh etc/meridian/defaults.conf-last-byte rc=2 hashes=2 sizes=1 root-stage-check: file differs: etc/meridian/defaults.conf
/bin/bash intact rc=0 hashes=4 sizes=3 root-stage-check: dev 508b0074262ebdef74ac10c0fd8e167dea3639042bb7d49426c3a03b6709d69f
/bin/bash version rc=2 hashes=1 sizes=0 root-stage-check: preview version mismatch
/bin/bash etc/meridian/defaults.conf-last-byte rc=2 hashes=2 sizes=1 root-stage-check: file differs: etc/meridian/defaults.conf
RECEIPT_PASS cases=44 good=2 expected_refusals=42 unchanged=44
22b9dbaa8143c0d08f032cb6fe821f1913f4e74e196d9163de553c260cc95b85  offline.log
95a47cbee41cb7fa2a092c28a75cc178d8b4bcdbf55d5f44a706412e72328358  offline-retry.log
```
