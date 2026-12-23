# Meridian OS S3-INIT：可信内核的纯服务依赖计划
- 测试日期 2026-12-23 UTC。基线本地 `26fc1be94391362fbb94b551a42f76c9b126f1fb` / tree `35649b450ca1ad0e09394f13d7c50cf46aa67b72`。
- 冻结候选 `abc93a83c24a8bc63cc2d2ede4208d59ddfa99b2` / tree `68268cfff2e1efea7c0ac107a80cafd66329c0d0`。
- 独立版本化内核私有纯值计划器，不使用 S3-MOD 活动注册表、不执行任何服务、没有 PID 1、帐号授权、路径或磁盘持久化；不改默认启动行为。

## 行为与验收
- 每次按值提交最多 12 个稳定非零编号、每项至多 6 个必需/可选依赖。现存依赖必按先决者在前，若多个服务同时可排则选最小编号；停止为精确逆序。可选缺项不阻塞，返回每服务整个依赖闭包内最小的缺失可选号，因而降级信息一致传递。缺必需项、版本错误、重复、畸形或循环会返回对应错误和可定位编号，结果列表与计数均空；有环时报告实际循环边而非其他被堵节点。
- 现有 S3-MOD 注册表的依赖/启动行为不变。这个私有组件不链接注册表、不调用调度器、没有回调、全局计划或进程状态，不运行任何下一步。调用者丢弃结果即可取消；后续失败或重算不会修改已取得的副本。没有 PID 1、实际启动/停止、执行业务路径、监管/重启/限时、登录权限或持久配置；整个 S3-INIT 仍未完成。
- 固定存档工具经 Make 验证 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。干净默认 `make all check iso`、裁剪 `make all check` 各通过 23 个固定脚本测试和适用宿主测试；原版双固件 stock smoke 通过。stock 的受控 Virtio 写回与独立的故意 #UD 与 Live 零写分开。正式和 QEMU 夹具链接的是字节一致的计划器 COFF；未解析符号只有 memcpy/memset。两份裁剪链接没有计划器符号、原模块注册表仍保留；另留存非法构建选项拒绝记录。
- 宿主 6 组用实际 Rust 对象及 ASan/UBSan C 边界；包括 2,000 张随机有界非环依赖图，独立闭包核对、打乱提交顺序复算，11 种循环长度，精确最大容量、坏数据、必需/可选依赖和无部分结果。实际双固件各 8 项计划器 Live 断言、各 4 项裁剪断言；真实夹具重复计算并丢弃 128 份计划，核对线程数量与已回收计数未变，之后 COM1 和真实 PS/2 的普通 TTY 输入继续可用。
- QEMU TCG x86-64 Q35、1 核、256 MiB、无网卡；SeaBIOS/VBE 1024×768、OVMF/GOP 1280×800。Live ISO 只读，另附可丢弃合成测试盘。两介质 QMP 写字节、写请求、flush 均为零，前后 SHA-256 不变。OVMF 变量仅临时副本，未访问真实设备。正式宿主和固件首次运行无意外失败，所有预期拒绝均留证。未验真机、KVM、用户态、真实服务执行或故障监督。

## 复现
`E` 为解包证据目录，`RUN` 为新建外置输出（`mkdir -p "$RUN"/{build,host,guest}`），`CACHE` 为前述固定缓存。工具与固件版本/哈希见 `build/tools.log`。只顺序开启 QEMU。

```sh
# 候选干净产品工作树
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" "$RUN/host"

# 另一个候选同树的可丢弃工作树，只用来挂接外置夹具
bash "$E/tools/fixture-build.sh" "$RUN" "$CACHE"
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

从证据解包目录运行 `sha256sum -c CONTENTS.sha256` 和 `python3 -B tools/audit.py`。代表图为 `guest/{bios,uefi}-live-service-plan-done.png` 的真实 QMP 截帧，不含镜像、构建缓存或凭据。
