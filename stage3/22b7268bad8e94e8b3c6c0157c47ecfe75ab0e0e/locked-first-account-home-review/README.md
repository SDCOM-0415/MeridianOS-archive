# 3A-4：发布后复核锁定首账户与已用 HOME

主仓 `22b7268bad8e94e8b3c6c0157c47ecfe75ab0e0e`。测试基线 `f611b49e9642bad2d10e6e3a6cf1b959e45b3b40`，送测树 `1e36ba09a0b9e4a223cde353a4028f52ff7f063e`。2026-12-28 UTC，独立 x86-64 Linux 容器，Debian 13，rustc 1.85.1 (4eb161250，LLVM 19.1.7)。

仅测 `os_ext4_first_claims` 独立库的 `claims::published::verify`。手工合成稀疏内存页，无盘、凭据、授权签发、部署材料、QEMU 或截图。原预约、锁定 MFAC、账户和目录创建身份不变；重开按**本次**完整绑定与清洁 JBD2 下一序号核对，旧快照失效不代表损坏。只读接口不发布账户、启用登录或提供写权限，不证明真实排他、防回滚、持久写入或来宾启动。路线图未改。

## 执行

`$P` 为存档测试文件目录，`$BASE`、`$CANDIDATE` 是两份源码树，`$OUT` 为独立空目录。使用相应 Rust 目标 core，裸目标可由 `BARE_RUSTC` 指定同版本独立 sysroot 包装器。矩阵按 docs/ext4.md 的预约档在 O2/Oz 下加 `-Coverflow-checks=yes`；类型负例初跑使用普通宿主 O2。

```sh
bash "$P/matrix.sh" "$BASE" "$CANDIDATE" "$OUT"
lib="$OUT/x86_64-unknown-linux-gnu-2/libmeridian_slot.rlib"
bash "$P/extremes.sh" "$lib" "$OUT/edges"
bash "$P/check-read-boundary.sh" "$lib" "$OUT/boundary"
```

## 结果及关键日志

- 宿主 O2、Oz **各** `accepted=16 rejected=1907 original_lookup_and_setup=10`。含逐次失败 A `io=126 changed=254 lost=254`、B `io=163 changed=329 lost=329`。覆盖空目录、1/2/62 个文件、文件元数据更新后重开，旧快照、记录逐字节变更、错属主/代次/时间、非法名称、链接、额外目录与 B 被遮盖目录拒绝。沿原普通 HOME 路径检查，不读个人文件正文；旧首次配置仍拒绝非空 HOME。
- 单独 O2 极值补测 **12 接受、12 读前拒绝、4 组对照**，不含在上一项。覆盖票号 1/62、最大创建号与代次、发布秒 2147483647、最小和最大清洁序号。首轮辅助程序因两个未用导入被 `-Dwarnings` 拒绝，未执行；只改辅助程序，加入原普通/初始查询断言后通过。两项只读类型负例按预期被拒（E0599：无写/刷方法；E0308：无绑定 Source 不可调用）。
- 预备轮为 14 接受、1895 拒绝、10 对照，增加最低序号检查和重开覆盖后重测，不累计。基线 `git apply --check`、`git diff --cached --check`、新增三个文档引用检查通过。无默认调用者。

- 编译：Linux、UEFI、裸目标 x86-64 各 O2/Oz 三份预约库均通过（18 个 rlib）；普通 ext4 和不含预约的首次配置对象与基线逐字节一致（12 对）。缺初始配置或混用输出、登录、双盘预检四个配置按预期编译拒绝。跨目标只验证编译，不是启动验收。

## 完整日志 SHA-256（仅列摘要）

```text
18fd00733cff84175599f04c61d04422b2e02344bbb3ca42a8910085d2094fbb  host-preliminary.pass
72126bc30811e67ba33675f70659c3e3a428e51ba1e1f4b60849af88a58fac3b  host-o2.pass
2f78a01e5de099908fa909578fa90fe1eac90b1fb8b8755434396ae6fc7d1aaa  edges-harness.fail
31d40223a4fdb804c5b636ab2d80d211d0244e070fab9c5846af15985307fec5  edges.pass
2c713d1d1ce79057d8edf3014eb70d5cb71ee6091e53225e65b5542d35a9f127  read-boundary.pass
a552b4f5cf57697aff8a56726ef08519079d14090f2dcc8fc8e91eceef0b18db  no_mutators.expected-rejection
d23be43ff5a95cb6f877f584c0834ca8b1ba9d15026152c9380e21862d9b6d74  no_unfenced.expected-rejection
e0809eec2906a8fa8a7ee9b26d597824149b866909fc2c602e704317a6a3e3ac  static.pass
f4992e9d01842d15dd51d2266539355b7790cc38311b84908737ed0a143bfd6b  matrix.pass
b010c6cc1e7a5b9d5940446d38bf3edf1204d0f45f3e8d77821943e663444a30  lack_install.expected-rejection
c603fc05b646b79f34ecf1e5d71b4772ea6b6c3006c7f790af8076b67076de4a  with_output.expected-rejection
c603fc05b646b79f34ecf1e5d71b4772ea6b6c3006c7f790af8076b67076de4a  with_login.expected-rejection
0d7ca058623f9245889785ff5d632e6bcada0f269527bb2fd84794697763c651  with_pair.expected-rejection
```

根代理在独立检出核对完整候选树并重跑 Linux O2/Oz，16 项接受、1,907 项拒绝、原入口 10 项对照、无个人正文读取和无写/刷接口均一致。整体编译矩阵计数以主记录为准。
