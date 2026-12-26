# 已部署只读根：首任务、受限子服务及无授权拒绝

2026-12-26 UTC，主仓提交 `4f962fad0e1fb45389f66591985109b15aaf685e`；精确测试源码树 `c772e0d3efe613e918fd99315b474111ea30ec75`，基线 `7d3bdef1c5e1dfbd20791ccca0ef1c7208f21213`。

本批落地首任务的预留/回滚、同代受限子服务接线、mountd/deviced 的真实原生入口。全部来宾仅验证没有真正授权来源时保持不运行，未执行任何真实 init、服务、普通登录或用户态 Shell。宿主的合成授权和 HAL 不进来宾。

## 精确构建与介质

固定工具链，Linux x86-64、Clang/LLD 19.1.7、Rust 1.85.1、GNU Make 4.4.1；先默认构建及 check，再显式 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 下同次构建 installed-root-programs、live-resources、installed-root-base。默认 PE 556032 B；显式档 620032 B。五类宿主检查和 23 条 Python 检查通过。两种人工 GPT/ext4 布局独立用定制部署打包工具校验 MRDSYS、核对五 ELF、密封、复读双启动目录。此轮默认构建只验证配置与符号，不另声称默认 PE 实跑来宾。

| 程序 | 字节 | SHA-256 |
| --- | ---: | --- |
| mrdsh | 16384 | `c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a` |
| deviced | 7609 | `924175a5f0ca02eaa6342dd3afb55a0914d1ec5bc34236891bc2a4ad8f7ae724` |
| init | 8377 | `30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe` |
| logind | 14258 | `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f` |
| mountd | 7792 | `8fa932bb25e7f544829ad0a92609139801a8ac540ed25784de08caa625d27eaf` |

## 最终树的真实双固件来宾检查

QEMU q35、单核 TCG、无 KVM，不联网，只接只读光盘与单一只读 64 MiB 人工数据盘。两种 ROOT/HOME 布局各用 SeaBIOS / OVMF；逐次与前后摘要核对，数据盘与光盘无写入、无刷盘，来宾到达受限停点后由 QMP 退出。截取画面只含启动与拒绝信息。

| 布局 | 固件 | CD 读字节 | 数据盘读字节 | 写请求 / 刷盘 |
| --- | --- | ---: | ---: | --- |
| A | bios | 647168 | 8263680 | 0 / 0 |
| A | uefi | 776192 | 8263680 | 0 / 0 |
| B | bios | 647168 | 12577792 | 0 / 0 |
| B | uefi | 776192 | 12577792 | 0 / 0 |

四次均核对 init 的 8377 B、2 个段、3 页，五个 ELF 都从真实 ROOT 读取并匹配本次构建哈希，挂载与设备信息正常；首任务没有发布。关键串口：

```text
INSTALLED: ROOT /sbin/init build matched; bytes=8377 loads=2 pages=3
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: storage queries checked: mounts and device; no process delivery
INSTALLED: init not published; status=4
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

## 构建失败与修订

v1 默认档通过检查，组合档因不共享同一 FFI 类型及切片复制引入主机运行辅助符号失败；v2 复用已存在的 ABI 类型，用固定范围复制，没有降低警告或引入替代实现。备份封装时产生过主机打包工具/模板不匹配的拒绝；使用同一参数同时构建专用工具与模板后正常通过。整合介质首次缺少 mke2fs 路径，使用容器已校验的标准工具后重新生成独立文件，不改候选逻辑。

## 摘要与各部分宿主证据

[首任务与容量](first/REPORT.md) · [受限存储服务入口](storage/HOST.md) · [固定角色子进程](child/HOST.md)。它们对应各自受测源码树，不能合并计数或当作运行了目标 ELF。

| 私有原始记录 | SHA-256 |
| --- | --- |
| A-bios serial.log | `a72ad7d56b22e586dcd5c6ad2eba5e71af65468829fb0bb2cb352866e7ecb86a` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `f053de36d1417d971e58c775b44cc12340875288d1b2f35f0cb991a0a1ea0321` |
| A-bios screen.png | `4ea2be531867c000b8e1488dc9f40c79158fbb27289bec3f07d32b35e609d308` |
| A-bios results.json | `3394cd5309e4fc6e148f5143ef8fd97a170a2cafc5772e6ca59671ec3f08c2b7` |
| A-uefi serial.log | `d6f1020190382644dd718e172167f44825034ca92d0726457912155273808fad` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `2b2cd45a747d6ac7fa61ef075215cf66f4c57086391f10b454de1bba21974ce1` |
| A-uefi screen.png | `7c79b53b6764fa42c70c09df465b28fab12518ef5ac1c369cbacd85e454955ee` |
| A-uefi results.json | `6cfca836297bebd74b6795e758ea6f7435e9e2014fc229ce4ab0818bd387ab07` |
| B-bios serial.log | `657f1ea48285442c99c0b2cff868e7fbf91c0a516bec797f5d030605b69c141a` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `9bfc596d61188bd241f13c8e9984141c259ef07d8a15e1f556deef9f8ac943a1` |
| B-bios screen.png | `5e1323ca84295a57ee8411df5a26b9334536866e64ea86a0e7082253e832169c` |
| B-bios results.json | `21d9a66b6fad7d2ae4c0bfe51111ecaa882503d239f8181d3a43fc101e3206a5` |
| B-uefi serial.log | `34d6dace469608430b7380ea99ff8f97317d75d202723ca80fef640655dbabd4` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `c8c3a8df483be41fd99728e60d263f80ae394dfb191973850bf5fb243f5818f6` |
| B-uefi screen.png | `dd86e57050325c75c80d3196093fff133ffe67c388b46b1be26db454720b36bc` |
| B-uefi results.json | `a50a002232faba5a17db3870769dcd64bb12561d54568d207d1158213d73a8c2` |
| default-v2.pe | `c41c075d75cb1fea293aba9b99c7873c1f77130aeb2f3b76bb67b77ed1fa2e32` |
| guarded-v2.pe | `733d76ced6da90040733d56a3f25cf3a1f05f7ad4b9eb727eae4c4555b02f249` |
| build.log | `0de75141f787825b7138ef7c75f36804f8d19e4c8a4e7712e93b466a1da48d2c` |
| build-v2.log | `11f46a7529319412e6edf2fe5fb9f751542159946cf37f1932a0a2f9bbeb26fd` |
| fixture-v2-missing-tool.log | `2b1cceac99528de0cb3c6e7df2b0a38783c7ccf494f0aae149645ec56f70dad3` |
| fixture-v2.log | `5e901806b28db14cdeaee52eb3a4d4da20600128e92713ffdb9a25238b4fb922` |
| iso-v2.log | `caf54e639a38f56b56cac30be0da7d62686623251537be6d864f186694088bff` |
| qemu-preflight.json | `7aa565ae0d855a8b1076953a8e3b332d23a36d02473d962c2b4dbcebab2f35cd` |
| qemu-preflight-verify.log | `6a2525819e7f9f53b8b8636496309bab0e6313df582db4c249e920a13047d37f` |
| qemu-v2.log | `46c5eab7fd4f186f5ca798994d60f20f69ddf39e6072978ac78bc02e677996c2` |
| qemu-v2-verify.log | `6a2525819e7f9f53b8b8636496309bab0e6313df582db4c249e920a13047d37f` |
| A deployment.iso | `045afedb8932da299fe26aa4585eebc87078a1a0990be70f014f5e1484a0b35e` |
| A medium.img | `e49b11f5b4027b8f496fc93bc5b023840d40e04acd44da533746a2a4c318c7a1` |
| B deployment.iso | `f4077c8cd90fa09a3bc9b24ae3bb89f46bccdda07d2254dc52bedfd9b1e61e6d` |
| B medium.img | `2c88fd6660aaf549c329e639eb5c41e281788cea8cc12483b9d9d6f465acceec` |
| installed-first-guard-smoke.py | `480edaf452b89207378756d592051348a76f716b4993e47dca27b403bce7c70f` |
| run-first-guard-window.sh | `5412095ed876ae70b984eb2968bd3240631d91eb241886de3dfe7f6309beb94a` |

只存结论、关键日志和摘要。未上传原始日志、镜像、运行夹具或测试包；两张最终来宾 PNG 私下交付。未改变路线图勾选。

## 新封签的宿主交叉复验

在同一最终整合树上重编宿主交叉夹具，用本报告的实际新五程序及 A/B 人工只读介质重跑同一矩阵。GCC + UBSan、Clang 各两种布局，总计 252/252、252 次资源归还与 252 次五角色严格匹配、零写；介质前后摘要保持一致。结果文本与独立子项的同矩阵逐字节相同，SHA-256 为 `d5feb0c94ad0ae597fbab0753611cf5e31c68906ffc974f16ad29434cc5372bf`。这是另一批实际封签的重复交叉验证，不累加覆盖用例；仍通过宿主模拟 HAL、授权和 logind 对端，不等同运行目标 ELF。
