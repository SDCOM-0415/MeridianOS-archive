# D-029：系统文件清单 v1 离线复核

- 主仓提交：`a747dd1208016b0ed10134bfa1bc2bd9089eeb9e`。对应本轮受测树 `2358869b5978d1604c9951c64cf9e1b95f49f1de`，对照基线 `7afe47bdd433f8effb572a7ed644ac8ee89f5c53`。
- 2026-12-26，隔离 Linux x86-64 云端开发容器，GNU Make 4.4.1、GNU coreutils 9.7、Clang/LLD 19.1.7、Rust 1.85.1、Python 3.13.5。主仓固定工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，按仓库规定使用已校验缓存。无 QEMU、加速器、真机、外部设备或磁盘挂载；纯宿主测试，无来宾画面或串口日志。
- **通过范围：** 仅宿主 `manifest`、`check-system`、`verify-system`，无堆编解码器、旧工具兼容与打包资料对照。本次改动没有启用新的部署启动路径；源和候选分别重新构建的部署 PE 完全相同，故按不涉及启动的缩减范围验证，未运行启动回归。不能据此勾选 S3-BOOT、S3-INIT 或任何阶段条目。

## 可复验步骤

分别从干净的基线与候选源码导出构建，两个目录均从无旧构建产物开始。内核为默认配置的部署模板，`EARLY_ELF=1 EARLY_RUN=0`。以下 `baseline`、`candidate` 代表这两份源码，测试文件另放。使用 本轮宿主复验脚本 `check.py`（SHA-256 `df956035e9ceeb3109f953840dd9d45fb3de8f011842345b094f4a0626ae095f`）。

```sh
set -eu
umask 077
export LC_ALL=C TZ=UTC
for d in baseline candidate; do
  (cd "$d" && make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 \
    SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool root-layout)
done
for f in installed-root/kernel.base early.img root-layout.tsv live-resources/MERIDIAN.RSC; do
  cmp "baseline/build/$f" "candidate/build/$f"
done
rustc --edition=2021 --crate-type=rlib --crate-name meridian_installed_root \
  --target x86_64-unknown-uefi -D warnings -C panic=abort -C opt-level=2 -C no-redzone=yes \
  --cfg mrd_system_manifest_v1 candidate/src/resources/installed_root.rs \
  -o libmeridian_installed_root.rlib
python3 -B check.py candidate baseline
cd candidate
export VERSION=dev ROOT_STAGE_SHA256=151e7f5e6e4c801f1e8ab19c5bf48638af49a537b16729c0f64471ff416a5223
make --no-print-directory -j1 root-stage
make --no-print-directory -j1 root-stage-check
stage="build/root-stage/$ROOT_STAGE_SHA256"
cmp "$stage/root-layout.tsv" ../baseline/build/root-layout.tsv
cmp "$stage/root/etc/meridian/defaults.conf" src/resources/defaults.conf
cmp "$stage/root/usr/share/meridian/LICENSE" LICENSE
cmp "$stage/root/usr/share/meridian/MERIDIAN.RSC" build/live-resources/MERIDIAN.RSC
```

还核对了暂存差异、两篇部署手册的 44 个本地链接及锚点、16 条按字节排序的布局与源码逐项一致；顶层 Makefile、原生 ABI 手册和已安装入口、读端、卷选择器及传统 Virtio 驱动未改。UEFI 目标的无堆库只做交叉编译，没有链接到启动流程。

## 结果

1. 真实构建的部署 PE、早期镜像、默认配置、许可与 TTY 资源参与验证。五个程序位置用**明确标记的临时惰性文本**，未执行，不是有效服务或 Shell。独立 Python `struct` 按规定顺序编码，`hashlib` 计算预期摘要，逐字节比较产物与回执；每次使用新目录。布局 A/B 各自产出的清单相同，卷标识只进入外层交接记录。
2. 46 次命令按预期成功，56 次取得预期拒绝（非零退出、无成功输出）。覆盖 1 字节和 4 MiB 文件、48 字节版本、超长或缺少计划、逐个缺少角色、缺少实物、服务摘要与文件模式不符、已有目标与临时名、外层和树内清单不一致、异版本和不同构建、路径/类型/角色/UID/GID/模式或顺序不合规范。部分差异用精确匹配该份不同内容的独立测试计划来核对：旧封装检查通过，新命令仍拒绝错误布局。
3. 另 32 次命令对比基线和候选的旧接口：两套工具 × A/B × 旧文本/规范清单 × `pack/check/seal/verify`。同一组输入得到完全相同的部署记录、封装 PE 与回执。两次独立构建的 `kernel.base` 均为 484864 字节，SHA-256 `51f9515f1697d94d1a01b4978546049c6ad8e8b06fcc4b711f07bbf3c1340c8d`；`early.img` 4112 字节、布局 1229 字节、TTY 资料 38130 字节，也均通过 `cmp`。原暂存目标与资料复核通过。

```text
PASS dev HOME A 1680 d71f8c11c88ab0ce068cb775c69cb0e4deaac4aee180a718c81176e59385c136
PASS dev HOME B 1680 d71f8c11c88ab0ce068cb775c69cb0e4deaac4aee180a718c81176e59385c136
REFUSED missing init mrd-installed-root: invalid system plan syntax or missing role
REFUSED changed service mrd-installed-root: root/sbin/logind: SHA-256 check failed
REFUSED wrong role mrd-installed-root: system manifest does not match canonical deployment
PASS independent canonical byte checks; successful commands=46 expected refusals=56
PASS old/new pack/check/seal/verify A canonical 484864 84ef9c5b36707f999fb78d7b51992eac9be5d1c783b4a8ec2f256a4ab7d5d1ab
PASS old/new pack/check/seal/verify B canonical 484864 49b8325031f286c916fff1c306d4214588c0cd0412df1b40e3ec65448d39b432
PASS documentation links/anchors 44 and 16 sorted entries
STAGING_COMPARISON_PASS
```

## 全量日志 SHA-256（仅留摘要）

| 环节 | 结论 | SHA-256 |
| --- | --- | --- |
| 7afe47b 基线构建 | 通过 | `77cc1c875d125a7a258070a103fe8d3d6f13ac8ae54903be5a3ce061ea610648` |
| 对应候选构建 | 通过 | `7e4b5965b91ea583f85cc9c749fb537eee4dacb0e201c11d7695aa811b7a2a7a` |
| 对照、交叉编译、宿主用例及文档 | 通过 | `1be633ece3bca3bd86b7fcfdb116f80df7ba0f2d39aeb98322040b3c0a7def96` |
| 旧暂存与三份资料复核 | 通过 | `c0951b570c79bff9e910c9306066b79cd0e6077d779d45e7ae9e9afde2a1340c` |

前一轮在 `e35527fc436ad25f66ebf30d877787b97ae81f3f` 对应的候选树 `6f9f999b9e2cff04cb4bdf4d9570479de34c04ce` 上执行相同构建、46/56、32 次兼容对照与暂存核对，均通过。当时手册是 43 个本地链接及锚点。

| 环节 | 结论 | 完整日志 SHA-256 |
| --- | --- | --- |
| e35527f 基线构建 | 通过 | `587e050dbd34414569b5b34d4942b4bbbe559c0b2d736d386ed002f284105391` |
| 对应候选构建 | 通过 | `19c34e5af3c403d4034c06cef9268bf885490ac678b1125ea9f3a9d4996bd602` |
| 对照、交叉编译、宿主用例及文档 | 通过 | `368266049b88cc22543566984e6054e740d532a6dbb87e353a8d17bfb04878cc` |
| 旧暂存与三份资料复核 | 通过 | `c0951b570c79bff9e910c9306066b79cd0e6077d779d45e7ae9e9afde2a1340c` |

早先从 `05aee8133c42ec1aec9211bf70a13f84089ee031` 开发时，同一批次也做了以下离线检查，结果均通过。之后按上表在包含新进程入口和只读盘支持的基线上再次复验。旧基线不代替最终结果。

| 环节 | 完整日志 SHA-256 |
| --- | --- |
| 初始工具与无堆交叉编译 | `7002b6f289a244698f5f7b5b152878bf1d3dcbfbe45e400af06ef90db04ed6e5` |
| 基线构建 | `5cf407380a89821bae2726e9b245c97b3647f77ab78f679389edad33e9162ca0` |
| 候选构建 | `cf6d92d866abade9f3905413aa11338dc19548fad88fbbab6d42b59fa557520b` |
| 初测 46 次成功、54 次预期拒绝 | `4b32375e0dd21bea4f8411992f5bff20c90a1229242e7512090841389d0a7cba` |
| 增加外层清单核对用例后 46/56 | `5b59b30bd5ea101099468a74cc0e7f4482cccdac0f52a984c0f9f4abcaad6726` |
| 纯候选快照 `d493d458feba5a40152cdbc967f031d4a20fe2ce` 再构建及核对 | `c80783da968126043cef6bc11e87bbe45be8d51c968f6ce2d6520e26f8efa857` |

没有非预期失败。未验证介质启动、真实根卷内容、不可变挂载视图、唯一根发布、服务启动、账户或登录；格式匹配、宿主文件权限检查和交付摘要均不替代这些验收。
