归档对应主仓 `934a5262b2af7aa987b95911e33f95a2539992c4` / tree `7c1209a61b45033f351a26dcfdc6a4c465db1525`，从 `919a3af4d217179c3cc4b4a83da54792b3873a57` 独立索引重放原补丁成功，四个文件对象等同原送验，普通会话命令补丁与这四个文件无交集。以下测试针对原送验树，不推称主仓来宾验收。补丁 SHA256 `bc5b80383b6be4ed60b35c0a6ce5d4d505a7146aa1bd6aaaebac699f27966200`。

# 双盘 B 的独占登记、会话保留及收回（独立宿主库）

- 时间：2026-12-27 01:37–01:41（UTC+8）。主仓基线 `e12076aa1645d625407218c8c9e57fd073c5c3a1`，送验树 `aac3d5dbc90487371668a841ea4456092d911469`。主仓增量仅登记模块、双盘接口、模块导出与文档；不改启动链。
- 环境：Linux x86-64 隔离容器，Rust 1.85.1，UID:GID 1000:1000。两轮使用同一宿主驱动和同一 40 个场景，分别运行于 tmpfs 和工作区普通文件系统。初始离线无分区卷样本仅用于准备数据。进入登记测试时新建两份独立的未挂载稀疏 GPT 文件盘，各 32 MiB，系统盘只读 0400，HOME 读写 0600。激活和普通授权由测试夹具提供，存储与事务使用实际双盘 Rust 模块，测试驱动不进入固件、内核或主仓。
- 编译：按 `docs/home-provider.md` 与 `docs/home-pair.md` 私有编译档复用未变更的根卷记录和 ext4 输出依赖。`rustc --edition=2021 --crate-name=meridian_provider --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1 --cfg os_home_provider --cfg os_home_pair --extern meridian_home=... --extern meridian_installed_root=... src/kernel/partuuid.rs`，宿主及 `--target=x86_64-unknown-uefi` 两档均通过。原单盘和默认档另做 metadata 编译。`git diff --cached --check` 及文档 9 个链接通过。与独立回调候选颠倒应用顺序得到相同树、两档 rlib 也通过；不据此认定进程注册已接通。
- 宿主：`rustc --edition=2021 -Dwarnings -Cpanic=abort -Copt-level=2 -Cstrip=symbols ... driver.rs -o driver`；`python3 -B check.py ./driver`。每次核对设备实际打开方式、原始标识、两侧排他锁、通知顺序与计数、原系统盘和 HOME 分区外两个区域哈希。发布后重开检查两卷 `e2fsck -fn`、`debugfs -R 'cat /user/notes.txt'`、`stat` 输出与预期字节、单链接、1000:1000 及 0600 一致。
- 每轮 5 次确认发布：新建、已等待子项的追加、覆盖、从零水位起步、丢弃暂存后以新租约重开。33 次无写拒绝，包括登记来源缺席、部署记录/设备不符、耗尽及旧租约、独占保留缺席或撤销、写端未回收、等待期间失效、放弃、显式收回后再请求。2 次结果不确定：首次写完成后保留失效、最后屏障未获确认；两者均在锁内隔离，解除物理锁后各释放一次保留与授权、收回登记。所有场景均核对重复收回无额外释放，不将隔离视为回滚。
- 非来宾验收：不含控制器实现、生产登录、进程回调消费端、真实硬盘、QEMU、来宾截图、跨重启或断电恢复。没有默认写路径，不勾选路线图。

关键记录（工作区文件系统）：

```text
create published owner=1 leases=1 pins=1 checks=2807 locks=2 writes=29 barriers=9 isolated=false
append published owner=1 leases=1 pins=1 checks=2707 locks=2 writes=17 barriers=9 isolated=false
retry-same denied owner=1 leases=2 pins=1 checks=851 locks=1 writes=0 barriers=0 isolated=false
withdraw-after-approval denied owner=1 leases=1 pins=1 checks=1494 locks=2 writes=0 barriers=0 isolated=false
lost-at-write quarantined owner=1 leases=1 pins=1 checks=1767 locks=2 writes=1 barriers=1 isolated=true
flush-8 quarantined owner=1 leases=1 pins=1 checks=1846 locks=2 writes=17 barriers=9 isolated=true
TOTAL 40 {'published': 5, 'denied': 33, 'quarantined': 2}
```

SHA-256（全量日志只保留摘要）：

```text
29aeaf8d8c8a30c11fe58d89c50c3c07167521f07f2e89f52ced48f2f1dcc528  目标与宿主构建
41aeabcf38dd11a7724811c2b911b560f8257c18ee6cd3e839b69b3e54438a89  应用顺序、组合构建、链接
4d0401b3f35e6db5db9cf156b71c393c0813d4768ea0b30b9f22dca3ccc84f99  tmpfs
985cf76694b081568577078c49b20b7346382ce708f65463c29503af0f81ea9d  工作区普通文件
879ce34d9245d34d8bd331250bad91b2a4ea6a37001f04287a25f98b6638d3a1  driver.rs
da578de0cbdd7d24692aa33ef766febab06e4f1502a35ee22181e15614d4018c  check.py
d62a4e5c75b94fa724fe759f048a87fd2877024b2a8f953fbba38a46b1f8da04  第二轮系统盘前后一致
c0015b63f2151bc2263bd79db6026d984ff1bc983d161a6382207b3dc3a4b90b  第二轮 HOME 前缀前后一致
04286f6b9283498ede7cd08be59c2364ce86497116eada5ae837e944344ade0a  第二轮 HOME 后缀前后一致
```
