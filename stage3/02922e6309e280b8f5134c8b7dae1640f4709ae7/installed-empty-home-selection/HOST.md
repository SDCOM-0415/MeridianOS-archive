# S3-BOOT / 3A-3：独立 HOME 卷根探测对照（仅宿主）

2026-12-28，Linux 6.18.64 x86_64 隔离容器，Rust 1.85.1、Clang/LLVM 19.1.7、GCC 14.2.0、GNU Make 4.4.1、Python 3.13.5。基线 `3a87435564c8e99c1af4a6e1b1e8254ca357b66f`，交付 `02922e6309e280b8f5134c8b7dae1640f4709ae7`；独立检出重放的候选树 `fc08f7be196472b3e58755d797cfa166874ada08`。无虚拟机、硬件加速、GUI 或截图。本记录不涵盖另行执行的固件测试。

## 范围与结果

- 对照原 `ext4_probe.rs::directory`，一个合成 4096 字节目录块只含 `.`（12 字节）、`..`（4072 字节）与 12 字节校验尾。原普通查找拒绝，允许空目录的专用路径接受；非空样本两条路径均接受。坏点项、长度、类型、链接数、校验尾或校验值均拒绝。没有生成磁盘、分区、部署计划、凭据、封装 PE 或文件树。
- 仅部署私有模块尾增加独立 HOME 回调。初选、完整系统核对前后、挂载复核均从独立的 B HOME 字段取预期分区及 FS UUID。仅 HOME 复用挂载卷根检查，要求 0:0、0755，随后复核超级块。ROOT、底层空挂载点保护、普通文件查询、原 v1 接口均保留。缺回调、版本或长度不足不回退。
- Rust O0/O2 各 84 条目录断言（含上述基础对照）、94 组合成选择/复核场景。取原 select、locate、matches_selection、Mounted::recheck 函数体，用仅含身份字段的测试结构、内存目录与测试回调隔离验证。覆盖 v1/v2、A/B、空/非空 ROOT 和 HOME、无效布局、缺回调、错 UID/GID/mode、UUID 不符、双层错误、长度、重号、换代、只读能力丢失。挂载复核实际运行的是孤立函数体，并非真实挂载。confirm/publish、C 注册、anchors、位图、底层普通文件查找与最终复核顺序只做源码检查和静态编译，未调用真实部署验证或存储服务。
- Clang 和 GCC 各接受 6 个新旧签名，分别拒绝 6 个故意交换的回调类型。部署对象默认档、前台程序档和回切均编译通过；保留 select/confirm/publish 三个 v1 符号和三个 v2 符号，新增 HOME 探测符号仅在部署对象。
- 普通与 Live 目录诊断的 ext4 对象分别与基线逐字节相同。模块 COFF 的所有差异限于时间戳、CodeView 源摘要及该调试节辅助校验值；普通 .text 7914 B，SHA256 `4080645e6c18f73ce137e3e7c1e7befd3c71cfa88c26cf7960ec86a91cb633a2`；Live 目录诊断 .text 7918 B，SHA256 `69afba113f3e1b85b7db14229ffb7a87a8824fb586a40e2b33a18e938a766370`。未从此对象对照推断整机启动、PDB 或图像一致性。
- 探索性 dry-run 两次失败：缺少 NATIVE_SESSIONS/NATIVE_HANDLES 时 Make 拒绝 NATIVE_STREAMS；默认未开诊断时没有独立的 Live module_services.obj 规则。补齐依赖、显式启用 EXT4_DIR_DIAG 后，均按实际配置复跑通过。

## 重现

在独立、可切换版本的干净主仓副本中，CHECK 指向同目录下的 check.py；配好项目工具链及 x86_64-unknown-none / x86_64-unknown-uefi 目标。仅运行纯宿主部分时，在含基线 Git 对象的交付源码目录执行 `python3 -u "$CHECK"`。COFF 对比要求前后编译路径与编译选项一致。

```bash
set -eu
old=$(mktemp -d)
deploy=(build/installed-root/boot/{reader.rs,modules,ext4-system}.obj)
ordinary=(build/obj/src/kernel/{module_services.c,ext4_probe.rs}.obj)
live=(build/live/{module_services,ext4_probe}.obj)
objects() {
    make -j2 "${deploy[@]}" "${ordinary[@]}"
    make -j2 EXT4_DIR_DIAG=1 "${live[@]}"
}
git switch --detach 3a87435564c8e99c1af4a6e1b1e8254ca357b66f
objects
cp "${ordinary[@]}" "${live[@]}" "$old/"
git switch --detach 02922e6309e280b8f5134c8b7dae1640f4709ae7
git diff --check 3a87435564c8e99c1af4a6e1b1e8254ca357b66f
objects
python3 -u "$CHECK" "$old"
make -j2 PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 \
    NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_COMMAND=1 "${deploy[@]}"
llvm-nm "${deploy[@]}" | grep -E 'os_installed_(select|confirm|publish)_v|os_ext4_probe_installed_home'
make -j2 "${deploy[@]}"
```

## 日志摘要

完整日志仅保留 SHA256。干净重放使用同一基线检出后按冻结差异应用并检查候选树；本地工具链分目标配置由 RUSTC 传入。静态构建仅编译选定对象和依赖，不执行目标程序。

| 步骤 | 结论 | SHA256 |
| --- | --- | --- |
| 原始目录 O0/O2 | 复现预期差异 | 3535745e2afdf511cade4bb4fd17ecfd8007300c8a601daccfdac8bfa1c835e7 |
| 首次基线编译 | 通过 | a39985ba227a2dc2ce0a2ee24221e4b460c18d33d60bbbf4d9a9852b7e6a20bf |
| 首轮中间候选静态编译 | 通过，后续收紧模块版本/长度 | 3fc3b0edcd91c67f84a0a3cf7e2b3c171472e18014c5f4ce3342ba96ed3389b0 |
| 冻结候选编译 | 通过 | 1fd3224431d8ec0e92b46f9b9fb287aa577b26d19d2b6249074d8308c5513377 |
| 角色与普通对象首轮 | 通过 | c966f31d3503952e7216bf1a2399f4861e1831721980bc4f244eecddb3916e7f |
| 缺少流依赖 dry-run 复现 | 拒绝 | 96204689aa7e465149b2d11be3b05736213d58ae585bf582cf9f349529a050aa |
| 诊断关闭 dry-run 复现 | 拒绝 | 613565c2c88c3bb23e4a188ed5ac2d12f278675330b693306992de34361f093b |
| 干净基线 | 通过 | 70840d1b39d40eabfc6d2368802a369c93771d464a1baa47aa51e8978fa20ba2 |
| 干净候选 | 通过 | c1398e802662c7dde8bb81169906d3141001cdeb417586a88ba165b66659a670 |
| Live 目录诊断，基线与候选 | 两次均通过 | 15d9fb19b5e8b960e820d7fcf82c5d3080b43884301d0dd94555c22e751a6a71 |
| 前台程序档 | 通过 | d6b6456b78f06d8dcecbb1375cdca04bb2abae73aa2ccf37f2890487acbcb5e6 |
| 默认回切 | 通过 | 0faa5899389dd217f1370ea2498b0e5e2d94fae14c9b1e58d9d9138edbeec483 |
| 最终纯宿主与对象对照 | 通过 | de5f8b3b6b476f455f099c0751f9f98ec029c9c2a7fbfcefc269e77f72340357 |

## 容量边界，不是介质验收

依据 system_package.rs 与 system_manifest.rs，普通文件正文上限为 7×65536 + 1024 + 1680 = 461456 B，前台程序档另 8192 B，共 469648 B。按 ext4_probe.rs / ext4_mount.rs / installed_io.rs 的**单组无日志只读**口径，假设每块 4096 B、每个 inode 256 B、4096 个 inode、10 个单块目录、没有布局外分配，每个文件独立向上取整。固定元数据 4 块，inode 表 256 块，文件最多 114/116 块，ROOT 合计估算 384/386 块。每卷封存上限 512 个已分配块，不能据此保证任意 ext4 产物可用。独立 HOME 另计；不能套用至日志卷。必须根据实际位图、计数、目录及不重叠的已初始化 extent 回读验证。

严格接收目前没有同进程写入器；未改变流式校验、布局输出或任何授权。未验证真实独立 HOME 的发现/挂载、硬盘启动、服务、登录、持久化或阶段里程碑。

## 发布复核与边界

主仓 `02922e6309e280b8f5134c8b7dae1640f4709ae7`（树 `fc08f7be196472b3e58755d797cfa166874ada08`）。另一份干净检出用 Rust 1.85.1、Clang 19.1.7 和 GCC 14.2.0 独立复跑冻结的目录和角色检查：O0/O2 各 84 条纯目录断言、94 个孤立选择/重核场景，C 编译器各接受 6 个正确的 v1/v2 调用，拒绝 6 个签名错误。真实 `confirm`/`publish` 的前后顺序只核源码，并未运行部署或签发。此发布复核使用了最终脚本扩展调试对象对照前的检查版本（`946835c313ea2eac7d7a3d68928568697bd258179679c5f4a418ca2688711a4e`）；目录和角色测试文件与归档版一致。

```text
source: unchanged ordinary inspector and public v1 prefix; deployed provider, selection, confirmation and recheck order OK
O0: 84 bare parser checks; 94 isolated selector scenarios; no device
O2: 84 bare parser checks; 94 isolated selector scenarios; no device
clang: v1/v2 signatures accepted 6; intentional type mismatches rejected 6
gcc: v1/v2 signatures accepted 6; intentional type mismatches rejected 6
```

另以主仓固定工具和两个公开目标交叉编译，仅链接 `INSTALLED_AUTHORITY=1`、首任务所需选项的部署模板与工具。不接受、生成或封装任何已部署输入。PE 模板 645632 B，唯一 .mrdroot 逻辑 256 B、原始 512 B 全零。

```text
d4fc3075e7758901248ac4635d94bc0f982b5dd91727e4aba38ae59f4f795b6e  .qa/host.log
64a57536c10538d8119d6010d23b145830d0b8a69e129138400b1996496d427a  .qa/template.log
b324c8d15d03db43a9e911448514388dd8a73ef8a5c0d506b455d2978e192da6  build/installed-root/kernel.base
```
