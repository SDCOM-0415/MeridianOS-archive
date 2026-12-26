# 3A-3 / D-029：部署 PE 独立模板、离线封装与接收核对

- 日期：2026-12-26 UTC。主仓提交：`7110abc94d4dc0076cec9254529b6e50b73cb204`。
- 直接对照：`079b57eddbe54d64962beee5542ad2b614c48be5`。实际测试候选树：`02dde6055ca988d82aaa2a5f73edb06bb0a29e08`（6 个文件）。另核对更新前的 `03bd88db66368e3793da53c8c59d957c3da1362e`。测试范围不含后续其他补丁。
- 环境：独立 Linux x86-64 容器，Clang/LLD 19.1.7、Rust 1.85.1、GNU Make 4.4.1、GNU coreutils 9.7、Python 3.13.5；固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，由 Make 校验。
- **仅宿主离线封装与构建产物对照通过。** 未运行 QEMU、KVM、固件、来宾程序或真机；无截图。未安装、选盘、挂载、启动服务或测试登录。测试夹具不具备完整系统镜像或系统清单语义；不是 S3-BOOT 启动验收，不据此勾选路线图。

## 构建与隔离

在两个对照树和候选树中分别干净构建。三次均运行 5 个宿主测试程序及 23 项 Python 测试并通过。候选普通构建未生成 `build/installed-root`。独立请求模板也未生成普通或 Live 启动文件。

```sh
umask 077
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
```

对三棵树用 `cmp` 逐项比对以下文件，字节均一致。Live PE 为 1,019,392 B，距 1,031,680 B 上限余 12,288 B。只验证文件，不由此推断固件运行结果。

```text
a0e09a9c92fcfde883e759f56f72d58f0f74514ee21fa30e94ee16233fe474fe  esp/EFI/BOOT/BOOTX64.EFI
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  early.img
3b60e371f9226005ebc6468bb865c21d5827ce48c4bcd83c2e2231b60fe25675  live/BOOTX64.EFI
e00fcc2963c2fba2c20ab8df4a46e441306390010664e4524f8620aabc6061d7  meridian-bios.img
e9aea49eb0cb6918475334f00a2d4bf045ece670cd4f608d0af082bd2f20b580  MeridianOS-x86_64.iso
1eaec765b1ff1696baf9bcf3ffc20f76f8588044c12b9604082a05542e2609ab  MeridianOS-x86_64-usb.img
BINARY_IDENTITY_PASS
```

候选另执行下列命令。开发工作区分开构建工具和模板；干净工作区在普通构建后显式请求两者，两个模板 `cmp` 相同。`llvm-readobj`、链接映射和独立 Python 读头对照：普通和 Live 均无 `.mrdroot`；模板只有一项，正文全零，仅占第一个文件块的前 256 B。文档 12 个本地链接（含锚点）、5 个代码段及 `git diff --cached --check` 通过。

```sh
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool
make --no-print-directory VERSION=dev BUILD=../host-opt RUSTC='rustc -C opt-level=3 -C overflow-checks=yes' installed-root-tool
llvm-readobj --file-headers --sections build/installed-root/kernel.base
grep -F os_installed_root_slot_v1 build/installed-root/kernel.map
python3 -B check_installed_pe.py build build/installed-root/mrd-installed-root ../host-opt/installed-root/mrd-installed-root
```

```text
os_installed_root_slot_v1 0000000000552000
TEMPLATE offset=0x73c00 rva=0x352000 virtual=256 raw=512 flags=0x40000040 zero=true normal=0 live=0
```

## A/B 离线核对

使用审定的本次模板、同构建 `early.img` 原始字节和仅作运输夹具的 `system.manifest`（ASCII `MeridianOS D-029 opaque transport fixture` 加 LF）。在独占目录中按固定文件名放置普通副本。A 计划如下；B 仅把末行换为 `home B 5d237edf-1234-4567-b90a-111011121314 12131415-1617-4819-a021-222324252627`。

```text
MRDROOT 1 dev
kernel 477184 e0fa2f6f4396d3a511d7c59c30dc9f2af81c0077a997b658ecc5775df546dd67
early 4112 0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32
manifest 42 6ebb892c182b91ebe8f5a6f6fe8f70d38905bcf87580751dc905f7bfa829187d
root 12345678-9abc-4def-8102-030405060708 90abcdef-8123-4567-89ab-cdef01020304
home A
```

两档工具分别发送和接收，再交换角色。发送端运行 `pack`、`check`、`seal`（均以独立计划为标准输入）。接收端仅复制 `kernel.sealed`、`early.img`、`system.manifest`，运行 `verify 477184 <独立预期摘要>`，仍以原计划为标准输入。独立检查程序在封装前按小端字段和 UUID 字节构造参考记录、完整参考 PE 和接收凭据，不使用工具输出推导期望值。

两种布局各两次通过：独立参考与完整输出逐字节一致；模板、已有记录及其余 476,928 个 PE 字节（含节填充和后续节）保持原样；仅将摘要流中记录正文换回 256 个零字节即可复得计划内核摘要。新文件均为单链接、0444。正常与拒绝路径比较目录项、inode、链接数、模式、mtime 和摘要，未改动已有文件。22 项预期拒绝覆盖已有目标、待发布名已占用、布局 A/B 的计划或凭据拿错、沿用普通 PE 长度、普通或 Live PE 不含专用节。

```text
A sealed 477184 a401637c90aa8c2aaf7f97b3ba436e7561d0ef76b312a7fd9b191d0d3c7423ff
B sealed 477184 be29279495aa1104adf98e874f2f2ae160ee1b48fc2622af0007c2905280c697
EXPECTED seal mrd-installed-root: File exists (os error 17)
EXPECTED verify mrd-installed-root: sealed PE SHA-256 check failed
EXPECTED verify mrd-installed-root: deployment record differs from plan
EXPECTED verify mrd-installed-root: sealed PE length differs from plan
EXPECTED seal mrd-installed-root: expected a deployment PE with one .mrdroot slot
PASS 2 tools; 4 independent roundtrips; 22 expected refusals; 0 unexpected failures
```

首次调度独立检查过早，干净工作区尚未执行显式模板目标，报 `FileNotFoundError: build/installed-root/kernel.base`，尚未调用被测工具（validation.log）。模板构建完毕后原检查程序重跑通过（verified.log）。

## 完整日志 SHA-256

仅保留摘要和上面的关键结果。独立宿主检查程序 `check_installed_pe.py` 的 SHA-256 为 `f7f1ab2d3ce326c4a9d52060576a9a77a076f5a370829a4f0ba16128b943f7a2`。

```text
e870c277efec43fc143a020424c6c10208d490ce681ce1ef34b18c26243dbb3c  baseline.log
c01028b63f3210413d348ff7572eb8a635264d6af36cc4b68d6b317bba7d351f  candidate.log
47747e00a0733764e1d44c1694acbfe34d1421d79a03228771ffcb6d97ac9f98  docs.log
7c45ebfd54b75ef038d3ed206057798915e58a5c4b4e081217619027554a60e7  host-both.log
19098ff5be0bf09f457d44d8203cc50f0db5615b4c3fe210979cb5831c86b657  host.log
aac06dee5cc9a15dba51488bcb54eb59f25e0e0a5d794c3337dca9f6c12e9462  identity.log
b39eaa10a3db722a94dc4fb7742e9e3c1848470f203907ebfdd4fd1656b31405  reference.log
7f26e25edc8f89df538e5742ee10d7cfce73ab8ac67d4ce13e538cea5dc35178  template-both.log
cf3b63f3a3e5e046b5a0d3eb6d2689ba5e5157600168779c2a843919cdf99f54  template-profile.log
9d9f4b13a26b65cf0b2c61bb6f6484f811d8d5b60503a484f798ceb9c42079a5  template.log
bc01980c916f6d639084706fb2b97480db620d8cba24730e64c5098a2b5ffdc8  validation.log
1efc8ded5bd28d37093e70f4218e7633cf8d9ea126a7b28b34be0779f3468852  verified.log
```

## 主仓整合复验

实际主仓树 1159f49a227023a8ab10bf2a447cc860add0aeb4（包含此前首户核心和 Shell 前台组件）。干净 all/check/iso/usb 通过。独立对照上一批，普通 PE、early.img、Live PE、BIOS 镜像、ISO、USB 全部逐字节一致。随后在同树显式构建 installed-root-base / installed-root-tool，用该工具同时模拟发送端和接收端并复跑独立 A/B 核对，共 4 次往返、22 次预期拒绝，无意外；仍未运行、安装或部署该镜像。构建日志 SHA256：15bc08cde14cf55081b4d7410fcb034f7f7895dc3cd3536c7543d8978e56688d，封装核对全量日志 SHA256：2126e5eb8766d15e7c88d70d3e9ec7439b5d4febd1b899f6b97e63a9f9a32d09。
