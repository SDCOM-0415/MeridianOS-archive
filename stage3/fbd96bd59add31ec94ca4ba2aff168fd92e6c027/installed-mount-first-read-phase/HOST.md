# S3-INIT-1：首次挂载失败的调度分段（仅诊断）

2026-12-28。基线 `2ce58f4cbad04bcba6a46948fc2f30a03d5e76f9`，实测树 `f4dd51b2141409ae880133c230bff29861edcd1f`。x86-64 Linux 隔离容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0、GNU Make 4.4.1。主仓校验固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。未使用 QEMU、真机或加速器，无来宾截图。没有部署核准、介质封装、注册认证后端或实际挂载时序结果。

## 观测边界

只在原先显式的 `INSTALLED_MOUNT_TRACE=1` 中，实际 init 失败且已排空、首条 BIND 或 READ 的原行有 post 时，另报两个桶：停泊到对应控制台轮次的调度取样、该取样到本票首轮 pending 原有时钟。不是精确的 FIFO 选中时间，不据此推断纯授权耗时。

- 现有 scheduler 的 PARKED 回调只有在下一位是控制台时才提供转交样本。控制台为优先级零的协作线程；已安装启动循环在让出前依次调用进程回收、init 轮询，后者每轮调用一次服务 IO 轮询。后者在取队列前用掉当前样本，空队列、其他票先行、未取得保护也不往下轮携带。没有为让出、退出或中断补造样本。
- 只有当前被追踪的 BIND/首读入槽时才标记该项；同一个 Exchange 被选中时冻结对应样本，不另存请求号或身份。pending 取实际选中的槽，既有检查仍先要求有效服务、当前所有者、同一代次和真实停泊。没有首轮时钟不打印分行；失配、还未冻结或重选不输出看似可信的分段。
- 仅复用既有读数，原字段、时限和调度均不改。真实第 0 拍可用；桶号 1 表示同拍，0 表示缺失，8 逆序、9 归属不确定。首读通过后 READY 发送还须在存储代理复核介质前后符合该次首读原截止，本项不记录 READY，不能据无首读失败推断发送成功。
- 下一次可验证观察：在独立核准的真实部署中，只在原行确属挂载首次读失败且有 post 时，按同次失败后相邻分行区分上述两段。第二段仍含控制台其他工作、选择和复核；任何缺失或不确定结果均不能用来认定瓶颈。

## 宿主对照

在测试树中运行，`$TESTS` 指向本次独立测试材料。将基线两模块置于测试临时目录，提取实际入槽片段、完整 poll、pending、Exchange::check 和观测模块。其余进程、存储、时钟、调度及日志边界为单线程、合成数值替身，没有实际设备、内核任务或服务权限。

```sh
mkdir -p .qa
cp "$TESTS"/split.py "$TESTS"/split.rs.in .qa/
git show 2ce58f4cbad04bcba6a46948fc2f30a03d5e76f9:src/kernel/installed_mount_trace.rs >.qa/old.rs
git show 2ce58f4cbad04bcba6a46948fc2f30a03d5e76f9:src/kernel/installed_child_io.rs >.qa/old-io.rs
for mode in s 2; do
  for side in before after; do
    python3 .qa/split.py "$side" "$mode" >.qa/$side-$mode.out 2>.qa/$side-$mode.err
  done
  cmp .qa/before-$mode.out .qa/after-$mode.out
done
cmp .qa/after-s.out .qa/after-2.out
cmp .qa/after-s.err .qa/after-2.err
```

每档 835 组，原始八字段、模拟调度顺序及复核读钟次数四份输出逐字节一致。每档含直接和间接转交、所有桶边界、历史操作已清理、双段逆序、早于停泊失败、次轮超时、已成功不出行、未闭合失败等。819 例应有分行，另 16 例无分行（包括 2 例操作正常完成后连原行也没有）。代表性合成结果：

```text
init-prior  原 post=3；更早 init 先消费，无新 PARKED→控制台       0 0
init-new    原 post=3；同样的队列，但有新的转交样本           3 2
all-zero    BIND 和 READ 均从第 0 拍开始且全部同拍             1 1
generation  换代后既有复核拒绝，post=0，读取时钟次数 0        无分行
replace     已选槽位被另一项复用，无可信标记                 9 9
reverse     转交时刻与停泊时刻逆序                           8 8
```

首版宿主提取夹具缺少 `wire::AGAIN`，rustc E0425；补齐夹具常量后先通过每档 830 组，增加 init 抢先和全零时钟用例后按上列 835 组正式复测。没有据此修改被测路径或放宽原断言。

## 未封装构建

两侧各按下列顺序同目录切换；仅构建，不运行生成的目标 ELF 或调用离线交付操作。

```sh
base="-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328"
first="PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1"
full="$first NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1
PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 TRUST_RDSEED=1 INSTALLED_PS2=0
INSTALLED_COMMAND_POLICY=0 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1
INSTALLED_OUTPUT=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 INSTALLED_MONOTONIC=1"
make $base tools
for profile in "$first" "$full"; do
  for trace in 1 0; do
    make $base $profile INSTALLED_MOUNT_TRACE=$trace installed-root-programs
  done
done
make $base all check iso usb
```

- 两个关闭档模板、对应严格工具及所选程序前后一致。两个开启档模板各增加 1024 B；所选 ELF、early.img 和 TTY 资源不变。各档仅一个 .mrdroot，逻辑 256 B、原始 512 B 全零。
- 默认构建 5 个宿主程序与 23 个 Python 用例通过，普通和 Live PE、PDB，BIOS/ISO/USB、两套 MBR 与 stage2、早期镜像和 virtio 测试盘计 13 件哈希清单相同。
- 不改公共 scheduler.c、调度顺序、介质校验或授权。不证明真实挂载超时原因、服务就绪、登录或完整启动，不勾选路线图。

## 未封装模板、日志和清单 SHA-256

```text
29fb0a063a72369a204745112dcb5229f1a1726abfdd31643c734103a8b0c710  after-base-off kernel.base 643584 B
2d47b8446286c0e3250572045f1e8d4d8cabc3ad76ba3c5ae608d34117d3d18d  after-base-on kernel.base 646144 B
6e022ef9f1525d0b24f759b714d57f6abdd2b8c0f0d108f711eef12bb42d84fd  after-full-off kernel.base 717312 B
1b9a8d7544d14d9f2b87385c9a200b205f16ab03f43f4b29bbf9a086c7521048  after-full-on kernel.base 720384 B
29fb0a063a72369a204745112dcb5229f1a1726abfdd31643c734103a8b0c710  before-base-off kernel.base 643584 B
4bda47473f5ada102da906f5c2bb321018cb1be5706c2991428293102120c371  before-base-on kernel.base 645120 B
6e022ef9f1525d0b24f759b714d57f6abdd2b8c0f0d108f711eef12bb42d84fd  before-full-off kernel.base 717312 B
458e7524aae690b4f0c4395db4737f88e5db969a25d004c42e35e116e2dae7d0  before-full-on kernel.base 719360 B

b8735eac2c5272a605dd825849142386e2899795c45bec8ff92122ca2a7c2c94  after-2.err
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  after-2.out
8441a09b710e761fe540196af7985cf493084551fa55b1c9b6681ce2e998e319  after-base-off-pe.log
ea626d23893307908cb77e11d10f118dd7f65be72a2d4a82835bf3c407f2cd80  after-base-off.log
2a4a8a178a8d7cebd4b8ad83076ceca5e2d746509bc2df1cf4f1a966756a5cef  after-base-on-pe.log
f7abbd2096c68b50c85928e0e5c129ca66f30b5d04aa1a334eb825e6239cd483  after-base-on.log
b3191aa076783b10bb9601e12e4bdb9a26d8a76935f3fb4c5d9b0f67123ed1de  after-full-off-pe.log
e7e31a613ee941ffd7e548b96e3f8a7bc40a0745f31122671a8538b3ec08177a  after-full-off.log
d6255713b4a9312e7a28e5974aced62e647c35e0e408505b282b34463abc7f08  after-full-on-pe.log
43784747c0dbc3c75d8988470189d0d7c1dcfca6e24de0bbadf73352175c2b5a  after-full-on.log
b8735eac2c5272a605dd825849142386e2899795c45bec8ff92122ca2a7c2c94  after-s.err
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  after-s.out
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  before-2.out
8441a09b710e761fe540196af7985cf493084551fa55b1c9b6681ce2e998e319  before-base-off-pe.log
ea626d23893307908cb77e11d10f118dd7f65be72a2d4a82835bf3c407f2cd80  before-base-off.log
cad9f43536da7c07de14b9e66a28048c5961ff991718ea6daea35ef7bcb819df  before-base-on-pe.log
ded2b59d86e204aeab926284ebdf3af3f66d9bae156ee4eb324b9761576f40ab  before-base-on.log
b3191aa076783b10bb9601e12e4bdb9a26d8a76935f3fb4c5d9b0f67123ed1de  before-full-off-pe.log
9ae651f5e4dbcf65e906537f343ed45921e382ad875bdeb72ff9e3fe8e40016c  before-full-off.log
2bddd3bb4a447676a9aa1a24a636b95cc5fa7292ab259eeb1fcf77dab3abd0ec  before-full-on-pe.log
aa65e5bf22d2897b12a1eb7491e67e897c20ced9b1b177ddee402fc49f138f9e  before-full-on.log
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  before-s.out
64463b9b5aa7898745a35fc429cb6ee93a5dfd4a3a00a24b69c94d49b44fc2ba  default-after.log
3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa  default-after.sha
61d994b5c49e4040f36b1fe7ab98d792d9a4981072599ce6c142c4059a53c15b  default-before.log
3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa  default-before.sha
30f30f57d36acc0e48d7ec8a70b34c405c81f6f395c317761e9f584d7a6d2303  first-fixture.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  tools.log
```

发布复核：主仓正式提交 `fbd96bd59add31ec94ca4ba2aff168fd92e6c027`。另外一个干净检出独立复跑两种优化的 835 组对照，前后旧字段、读钟与调用记录的 SHA 一致；只开启首任务及挂载观测的未封装 PE 构建成功（646144 B，唯一 .mrdroot 两种长度均全零）。不把模板链接或宿主替身当作真实部署。

```text
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  .qa/before-s.out
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  .qa/before-s.err
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  .qa/before-2.out
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  .qa/before-2.err
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  .qa/after-s.out
b8735eac2c5272a605dd825849142386e2899795c45bec8ff92122ca2a7c2c94  .qa/after-s.err
a993eca2d184c7b46d73bf0d0f798026a55971f256dceb20dd6d68ee086b01cf  .qa/after-2.out
b8735eac2c5272a605dd825849142386e2899795c45bec8ff92122ca2a7c2c94  .qa/after-2.err
7e9c2a11f14ceda5c76ae06a01c125c6ac5dfe61a679ce96f0a584d36ed63250  .qa/template.log
2d47b8446286c0e3250572045f1e8d4d8cabc3ad76ba3c5ae608d34117d3d18d  build/installed-root/kernel.base
```
