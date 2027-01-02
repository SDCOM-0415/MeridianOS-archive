# 独立双盘运行期见证：拒绝过期、错卷与回调中撤销

日期：2027-01-03（UTC+08）；主仓 `ba781f49b39be51bfc993ae45b6c1340fec2cc60`；测试树 `97f86a2a1568ec489b0929a0c6c2dce6b6c7b255`。独占云 Linux 宿主，Rust 1.85.1；另外交叉编译 x86-64 UEFI/COFF。未进行来宾启动、写盘、凭据或实际设备测试。

## 范围

正式分卷输出库在登记时要求独立部署预期、单次开机资格、同一个常驻见证、两名实际 ROOT/HOME 发布者的只读报告。此前取得的诊断页、能力位或一般只读挂载不能充当生产输出来源。见证不签发进程、文件权限或任何设备写请求。旧档调用仍保持；显式分卷档不能绕过登记直接构建提供方。当前没有接入真正的 HOME 可写挂载发布者。

## 执行与结果

- `MERIDIAN_SRC=<同版工作树> bash build.sh`；`bash host.sh`：O0/O2 各 33 项，共 66/66。测试调用实际 Rust `registration::register` / `Provider::stage`，使用合成的发布状态，不配置可写设备。覆盖代次顺序、ROOT/HOME 役期互异、旧登记不能重开、原见证不许换、D-029/批准/盘/队列/卷标/挂载任一失配、权利移除、HOME 事务变化但挂载未换、第二阶段取样失配、两源对象别名和主动撤销。
- 两组真实 Rust 回调顺序试验分别发出一笔合法形状的模拟 Open：对照在未配置设备处停止，在拒绝的设备锁入口正好调用一次；账本回调中主动撤销那组拒绝返回该 Open，设备锁调用为零，两个原预约均各释放一次。这不是写盘或有效用户授权。
- `TARGET_KIND=coff MERIDIAN_SRC=<同版工作树> bash build.sh`；`bash check-build.sh`：常规双盘输出档与显式分卷档均交叉编译。COFF 探针实例化登记、只读见证和原进程账本回调注册，留有外部发布者符号，没有链接真实来源。分卷档直接构造 Provider 按预期编译拒绝，旧档同一探针通过。
- 默认 `make -j8 BUILD=<独立目录> all check` 通过，含 23 项 Python 检查。早期宿主探针误从私有模块导入 Previous，早期 COFF 探针未公开其自身的测试关联类型，均修正后重跑；未把预试编译失败计入通过。
- 正式双盘挂载仍需把原封存和实际可写 HOME 发布者放入受保护的 BSP 生命期，接入现有持锁实际 I/O 和持久屏障，以及分开的真实双盘存储服务协议。目前只读 v1、不发布 HOME、不出登录会话，也没有双固件正式验收。

测试复用既有[合成 D-029 布局夹具](https://github.com/SDCOM-0415/MeridianOS-archive/tree/8872a5e1a2412dd736758b2f8e421365c66491f6/stage3/b438e158ddca0a306e44299e406c0d10c0147bc2/split-home-trusted-boot-entry)的格式。测试目录中的 `fixture-record.v1` 是旧宿主合成记录的本地副本；不把记录以批准材料形式归档。只留[日志关键段](excerpts.log)、测试源码和完整原始日志 SHA-256。

| 日志 | SHA-256 |
| --- | --- |
| first-host | `a8fb6db56ef69da0ca29974e11a41dbed65356b748554547407be271f6e3c790` |
| first-coff | `951cd0414f94e9f754de493555c84fd56da1d4ad862d325fbc2be311e0879018` |
| build | `fa87e9922a8e41416da8098552fe617e62c3818d739757855ef99129f81f6811` |
| host | `036b1398681e596d90a76724fda46471df85ce7491cdbf1316d2210125bbb501` |
| cross | `c4cf205f41efc3d1b5b7904980cd7db03d8b05d8342682d397aac062805d9d5b` |
| coff-probe | `4abab39ba4dd6fa093d5db8744add6172e8d74a8888aa0fa769ac5e4983a7584` |
| negative-direct | `22af816938f2f4e19396b489f0774a95bb8086c9f82a4de45bcdb2e710ddcd4b` |
| default | `c50a34f790c8f1e6e3c21cddc932b2e7da6adf330842f6fa6f2b302e4e755d6b` |
