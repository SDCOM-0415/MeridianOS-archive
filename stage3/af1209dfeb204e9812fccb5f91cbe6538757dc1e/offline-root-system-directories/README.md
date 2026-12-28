# S3-VFS：新 ROOT 的六个普通目录，宿主检查

2026-12-28，Linux x86-64 非特权容器；基线主仓 b33deeaa185db5a7b31ceb645ab18b09e8398ffa，候选树 e81d44cd1641e575ca6433eee0d93efeb903a456。Rust 1.85.1、Clang/LLD 19.1.7、GNU Make 4.4.1、NASM 2.16.03、e2fsprogs 1.47.2。仅宿主，不运行来宾、加速器或真机，无画面。未勾选路线图。

## 结果与边界

- 旧树、候选开、同目录关回切三次 all/check 均通过 5 个 C 程序和 23 个 Python 测试。build.sh 中除 mrd-installed-programs 外的 11 件产物各与旧树字节相同。检查了变更行的 7 个文档链接、标题、围栏及 git diff --cached --check。
- 离线工具的目标表由独立的完整明细逐字节比对。普通档 v1 的 ROOT 19 项，A/B 分别 559/575 B；v2 25 项，677/693 B。另开前台命令，v1 20 项，586/602 B；v2 26 项，704/720 B。B 多一行独立 HOME。新档固定追加 usr/bin、usr/lib、var、mnt、media、opt，debugfs 另查每个目录只有 . 与 ..，目录本身 0:0、040755。
- 全部为一次性 64 MiB 普通文件。运行生产 layout、populate 和分离的只读回查库；测试模块用独立执行器运行生成配方，不修改正式工具路径。最终旧树、开、回切、组合两档共 47 份 e2fsck -fn 均干净的样本，16 份按预期接受、31 份按预期拒绝。新档每档 14 个反例：旧树形、逐个缺目录、usr/lib 或 opt 或 home 多子目录、属主/组/模式错误、用 other 替代 usr/bin。另检查表内逐项改模式/改成文件/删除共 18 种、换序、额外项、错 UUID、短卷、HOME/ROOT 互换。旧读端不收六项扩展；新读端不收旧树形。额外 6 块不改变 512 块预算。组合仅验证空登录预检样本 RootA、RootB 和 Home，不创建账户、记录或凭据。
- 惰性载体仅覆盖普通 v2 的 Carrier::new / write / readback，A 128 MiB、B 192 MiB；缺末项均拒绝。载荷刻意是 1024 个问号，非 PE；合成文本与无效清单不能启动、部署或登录。双引导接收器组合只做真实构建及拒绝测试，不冒充双固件运行。无磁盘设备输入，未保留样本。
- 各用普通 v2、普通回切、未开镜像、前台命令+登录预检+双引导 v2 和其回切 5 档，与相应旧 CLI 对比。每档 23 组无效参数 × 2 工具，共 230 对，均返回 1、无 stdout、stderr 与旧版一致；设置运行时环境变量也不能新增 CLI 选项。inotify 未见工作目录创建或移动条目。接收树核验、旧输入约束、MRDSYS、预检与 CLI 分发源码相同。5 组无效 make 组合拒绝。已有目标及非空暂存目录内容保留。
- 初版曾引入不必要的关档 .text 差异，恢复原 HOME 检查调用路径后重测。最终普通关档接收器 .text 690539 B，SHA256 4e7369d04e6e56c21ca5b5ade0e61cd39d82f94d99f69b05cab5226ed0e90367，与旧树完全相同。未开镜像、组合关档 .text 也分别相同（484971、720859 B）。三种关档的**整个接收器并不逐字节相同**：仅 ELF 构建标识各 20 B、Rust 位置记录行号各 30/19/45 B，原行与新行内容逐处核对。初版 new/off/test-dirs/test-off 的日志只记试验过程，不作最终验收。
- 固定位置缺 mke2fs/debugfs/e2fsck 和配置，宿主 sha256sum 也非 root 所有。正式路径没有放宽：直接调用未改写的发布入口时拒绝并清理。未使用有效部署计划、签发材料或受信接收树，不证明正式接收/发布成功、根切换、运行时服务、挂载、写权限或完整 FHS。

关键输出摘录：

```text
Ran 23 tests in 0.247s
OK
exact target table: v2 B=true root=25 bytes=693 OK
.root.ext4.work/volume fsck=clean used=285/512 change="" accept=true
.root.ext4.work/volume fsck=clean used=284/512 change="rmdir /usr/bin" accept=false
.root.ext4.work/volume fsck=clean used=286/512 change="mkdir /opt/data" accept=false
inert carrier B=true bytes=201326592 readback OK, missing final row rejected
CLI pairs=46 byte-identical, invalid returned 1, no path created; combined=True image=True
fixed host installation unavailable: unmodified publisher refused and cleaned up
```

## 复核

使用两个独立检出，主仓规定的已验证工具缓存、Rust 目标与普通构建依赖。用非 root 的 Linux 用户，从候选检出根目录运行。Q 是本记录所在目录，B 是旧树，O 是新建的临时输出目录，均用绝对路径。E2TOOLS 指向受信 e2fsprogs 安装前缀（含 usr/sbin、usr/lib/x86_64-linux-gnu、etc/mke2fs.conf；本次用独立 Debian 解包目录），只供测试执行器使用。禁止把测试执行器接入正式接收器。

```sh
set -eu
export VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 E2TOOLS
(cd "$B" && sh "$Q/build.sh" "$O/old" INSTALLED_ROOT_IMAGE=1 && python3 "$Q/run.py")
sh "$Q/build.sh" "$O/clean" INSTALLED_ROOT_IMAGE=1 INSTALLED_ROOT_DIRS=1
python3 "$Q/cli.py" "$B"
python3 "$Q/run.py" --dirs --carrier
sh "$Q/build.sh" "$O/return" INSTALLED_ROOT_IMAGE=1 INSTALLED_ROOT_DIRS=0
python3 "$Q/cli.py" "$B"
python3 "$Q/run.py"
p=build/installed-root/mrd-installed-programs
python3 "$Q/check-tools.py" "$B/$p" "$p" "$B"
for i in old clean return; do head -n 11 "$O/$i/outputs" > "$O/$i/common"; done
cmp "$O/old/common" "$O/clean/common"
cmp "$O/old/common" "$O/return/common"
bash "$Q/variants.sh" "$B" "$O"
for flags in 'INSTALLED_ROOT_DIRS=1' 'INSTALLED_ROOT_IMAGE=0 INSTALLED_ROOT_DIRS=1' \
  'INSTALLED_ROOT_IMAGE=1 INSTALLED_ROOT_DIRS=2' 'INSTALLED_ROOT_IMAGE=1 INSTALLED_ROOT_DIRS=01' \
  'INSTALLED_ROOT_IMAGE=1 INSTALLED_ROOT_DIRS=ON'; do
  if make -n $flags installed-root-programs; then exit 1; fi
done
```

原始完整日志仅留 SHA256，不收录生成物。

```text
8b33d899b8d77c00a31b921863e4a62254bac17a4de808cccfb18181d168ed6d  clean-fixture.log
05e3e7b8478ab88acf31b81f6caaef2e55ab4d8ebe0c0acc1bddf3c640e21056  clean.log
836aaf5b2a2775b0812ced9bb712a81d76b964d318cfba0406325f4dec3b9175  cli-dirs.log
836aaf5b2a2775b0812ced9bb712a81d76b964d318cfba0406325f4dec3b9175  cli-off.log
2ee39ca0ee627cdf70203019a3d66a103f83a58adf32211cb850cb1aeba20939  new-combined.log
3908c22fdf97ac5cff5184b6928232fcfa08accf63a2b204f699cc7e1632c570  new-vanilla.log
f5c4b8bf758fc2d69cb5efc759fef6e479ffd6692ede4faec0a5011a87765fb1  new.log
d10545a1a59d50442d0842220bfdb1dde786394d62cc179021754e6b602f657e  off-combined.log
cf84190af18170cdaa3208e81bed94cbd54ed6a1c10aacca11c09f29683cd99d  off.log
190ec7ecabacddd3f8876d456f7e43931da2c5a3aef685d0549d41240ca90a59  old-combined.log
3908c22fdf97ac5cff5184b6928232fcfa08accf63a2b204f699cc7e1632c570  old-vanilla.log
3ae5b27434dee807a75bfd65016995c57f671725eb5ac2048986bd1be3843b48  old.log
dade6f0703bb43eea0cd9771f4c2233ae29fc7d319525e6c724ede10500f531e  profile-delta.log
4a93bd3a75e4864f61db6531350561c84c8708609917af452670421e78b2e872  reject.log
dade6f0703bb43eea0cd9771f4c2233ae29fc7d319525e6c724ede10500f531e  return-delta.log
4530a33ef573f753ef43752cdb47204a984510d3ebc8f477b9d10e7e89918cf5  return-fixture.log
a4d345241fa0db0856d1680de3fa0edc6e1c5eb61e9c1fff56d06c7e79c84297  return.log
0f4ae1e5e475cec289bbb5ccdf06f7d7b4ba8fd4f6c173f8cc82701ab1a3d732  shape-off.log
dfbf731ee79f18ab1ee434ba611974fdd758081af66390c3471b5270e4469df9  test-dirs.log
975d64c8594269ef5f770150b96d79156da41fd5bc582845fa79d5f8f774641e  test-off.log
d9d20ddff8d836b5dfe3018d0ffae31e4cba02f7764d2161e4ed392b9bf68d83  test-old.log
940e2aabfd477ee527827981156d4c17c659d8d5b5da4bdde557d9880d4f8386  variants.log
4a866b6a7ec6e50c0124619d30b27d1a93a29bc1412e16ddfeb9bca38de2c6e1  verify.log
```
