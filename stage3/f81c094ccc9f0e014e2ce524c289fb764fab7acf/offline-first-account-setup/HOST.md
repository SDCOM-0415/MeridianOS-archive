# 锁定首账户配置：离线宿主验证

对应主仓提交：`f81c094ccc9f0e014e2ce524c289fb764fab7acf`。

2026-12-27 UTC，基线 `8450e0ced58c0c3f197a486443560a93c1d44486`，实测候选树 `7a74be6ff522d8190fb6f7e36ff081f1548cbd1b`。Linux x86-64 容器、非特权 UID 1000，Rust 1.85.1、GCC 14.2、Python 3.13.5、e2fsprogs 1.47.2。只用自建未挂载的临时普通文件盘、合成安装上下文和锁定 MFAC 元数据。无 QEMU、硬件加速或截图。

## 结果

- `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 check`：固定工具缓存 11 项 SHA-256 通过，5 个宿主程序及 23 个 Python 用例通过。固件命令测试仅是单元测试。
- 独立编译 `first_account + meridian_slot + first_setup`，Linux / UEFI / none × O2 / Oz 六档通过，包括溢出检查。另按 `docs/ext4.md` 示例编译通过，新节 4 个链接有效。关闭时适配器没有外部符号；10 组错误混编或缺少前置均按预期拒绝。
- 比对基线和候选的 `ext4_probe.rs` UEFI COFF：默认、DATA、Live 诊断、部署存储四档分别字节相同。不据此声称完整镜像或启动回归。
- O2 与 Oz 两次完整宿主结果逐字节相同。**以下数值为每档**：主矩阵 241 个动作，其中 213 个零写零刷；20 次有写请求的文件盘操作合计 ROOT 771 块、独立 HOME 174 块、288 次 fsync。20 次槽及目录复核、42 次阶段或副本 e2fsck -fn 通过。独立进程重开，debugfs 核对锁定记录 120 B 全文、0:0/0600、inode、代次、版本；用户目录 1000:1000/0700、创建标识及 B 底层目录无回退。
- 另以同一代码走内存覆盖层，注入 4,376 次故障：808 次写前拒绝，3,568 次隔离。A/B 共表新建逐调用失败，分表和清洁续办覆盖全部写入、屏障、权限检查以及各段首尾读取；另测换代、写后丢应答和屏障后读回的数据受损。拒绝后不再访问。额外用例在 A/B 已建目录的待提交副本放入合法属主的保留文件，普通槽读仍为 Pending，严格续办拒绝，零写零刷，前后文件盘摘要不变。

## 关键记录

新建的写块数及刷盘次数，ROOT/HOME；A 的 HOME 在 ROOT 内。分表指 ROOT 上记录与父目录使用不同 inode 表块。

```text
A shared 75/0  24 locked     A split 84/0  24 locked
B shared 46/29 24 locked     B split 52/29 24 locked
B shared pending -> mkdir + publish 17/29 16 locked
B shared pending + existing directory -> publish 17/0 8 locked
A/B pending-time mismatch: 0/0 0 Rejected(Conflict)
A/B existing-retained: 0/0 0 Rejected(Io)
```

早期快测与重新构建交叠，`pending-time` 命中旧探针，意外继续到 Locked，断言失败（覆盖层 46 块，未写入文件盘）；该次作废。改用独立构建目录并在整轮前后核对探针和库的 SHA-256。最终两档 A/B 共表和分表的时间不符均拒绝，零写零刷。

**只逐步提交，不跨卷原子。** ROOT 准备、有效 HOME 建目录、ROOT 发布各自使用原日志和 8 道屏障。仅在独立复核的清洁新副本上显式续办，不对隔离原件重试。未验证脏卷恢复、硬件掉电、实际部署核准与排他设备、持久创建标识分配器、命令行安装、登录或会话。未创建或读取凭据。Locked 不等于启用账户。

## 复核命令及日志

`Q` 指宿主测试脚本目录，`O` 是空的独立绝对输出目录，`BASE` 是独立基线检出；从候选源码根目录执行，三目标 Rust 工具链、none 的 `NONE_SYSROOT` 及上述宿主工具需已就绪。

```sh
bash "$Q/combinations.sh" "$O"
for opt in 2 z; do
    bash "$Q/test.sh" "$O/x86_64-unknown-linux-gnu-$opt" "$O/trial-$opt"
done
bash "$Q/config.sh" "$BASE" "$O/off" "$O/x86_64-unknown-linux-gnu-2"
bash "$Q/docs.sh"
```

日志仅保留摘要及上述关键段。测试脚本清单 SHA-256：`acd9158d57467a44d213d35b0c5a15ab0615c4c859cb13e95616d4a1b23c2c57`。

```text
8e560e0f73fa0ec0de41c7928d3fa36c077f437ce5363ee7946248f56559f15a  verified-build PASS
39b7c6895e3b7bab94f849371701ed8a522b936c3c3de60a9a3f7dd2eeaa6ce9  verified-2 / verified-z PASS, identical
48e6a78116b42c29101a91c72ff70bc5e3e8e536f8513a7b3bdd7803579a1ca1  config PASS
a223a1daa0a3097ad8359d964781b2f03828339ba8a78c6f529966696e69ddc3  docs PASS
46a1bd9d276e05312e489a8f6f1b0e5697e34a486a40f8a0819fbdecd7ba21ac  final-check PASS
6c13d346820e1c6f1ed12e82fcf1053c8bc6ba3bd1927ab827f5733833db386d  quick2 FAIL, invalidated
a72044c6e67ba944218fb11d3b7d42ba2650d1025925ce9f539c52f7f1f582d5  quick2b PASS, superseded
```

## 主代理独立重放

从精确基线 `8450e0ced58c0c3f197a486443560a93c1d44486` 独立应用五路径差异，索引树精确复现。另造独占 A/B 普通文件盘，重复 O2 全矩阵（241 动作、4376 模型故障、独立保留资料拒绝），结果 SHA-256 `39b7c6895e3b7bab94f849371701ed8a522b936c3c3de60a9a3f7dd2eeaa6ce9` 与原日志完全相同，不重复计算场景。独立编译 UEFI 和 x86_64-unknown-none Oz 通过。

另以 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check` 编译默认版，5 C 和 23 Python 检查通过。与前一提交的早期镜像、默认 EFI、Legacy BIOS 和 Virtio 测试盘逐字节相同，原始日志 SHA-256 `f5e46c4a81cf52d5d0497950d4634261f79c6365fccc75b49103d8bd7e0d71eb`。本适配器不链接默认入口，没有重复运行相同默认镜像；未对独立离线配置档做来宾或真实部署验收。
