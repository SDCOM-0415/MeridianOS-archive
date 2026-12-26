# 3A-4 首次普通账户的锁定元数据事务：独立组件与宿主合成树

2026-12-26（UTC+8）。主仓提交：`747c36b4f16c977ae4e29727275c12676ab3a3f3`。开发基线 `07fd511ad4407e57f64e889e2d41a17a5573f3a2`，本次测试使用其上仅新增两文件的干净索引导出树 `4d6cbe09656019b422fa4ca9047e0e219e596a51`。本报告只覆盖下列内容，不是来宾验收。

- `src/user/first_account/lib.rs` SHA256 `330d2d04b0f9858eb0ccb22f474dd33bbd183f7cad45607c5a9d908fce802b02`
- `src/user/first_account/README.md` SHA256 `daf456025e096655b15e530e4047e9b906e75f827f512a5555a539252b91bc08`
- 存档测试源码 `tests/first_account_fs.rs` SHA256 `0eac932ca4bc5f61a9507c11fa6223c65960b6b45f93b3b7ca8f67361323662a`

## 范围与结果

Linux x86-64 自有容器，Rust 1.85.1（4eb161250）、LLD 19.1.7、GNU nm 2.44。临时合成目录树在 tmpfs，单写者，UID/GID、目录模式、受保护创建标识和挂载代次由夹具建模；不改宿主文件属主，不操作块设备，不接触口令。每次重开都从合成树读回新状态，不依赖前一个服务对象。

- 裸目标 `x86_64-unknown-none` 的 Rust 对象只引用 memcmp、memcpy 和 memset。按仓库 SDK 脚本与对应目标的 compiler_builtins 静态合并，ELF64 REL、入口 0、无未解析符号。不是可启动程序。
- 宿主 `opt-level=0` 与 `3` 各 **8/8 通过**。A、B 两种布局都按准备、创建目录、发布的顺序写入。核对 1000:1000、0700、锁定记录、同名主组语义及 B 的底层目录未改动。已发布后重复调用不重写。既有分配、保留资料、外来目录、格式或权限冲突、丢失目录、不同部署、未挂载 HOME、Live 均未创建替代记录或替代目录。
- 每个优化档、每种布局：首次操作的 23 个 I/O 故障点和 22 个视图变化点均返回错误，再打开恢复；另在待建目录、待发布两个状态下，分别于 17、15 个恢复步骤中断并再次恢复。拒绝成功应答但未写入的准备、建目录、发布操作。验证多次重试不重复创建或发布。
- 故障注入只在适配器操作边界进行，包括写后确认丢失；不模拟物理扇区撕裂、真正掉电、并发修改、实际 ext4 日志或内核权限。原子写及受保护标识是待实现的后端保证；不宣称两卷同时原子更新。
- 对照 AGENTS、README、路线图、D-021/D-029 和根卷设计；`git diff --cached --check` 及三处本地链接检查通过。仅独立源码及说明，未接入 Makefile、内核、启动链或镜像，因此未运行 EFI/BIOS 构建、QEMU、真机，无固件截图。未执行登录、凭据、管理员授权、真实持久化、Shell 或 3A 整体任务；没有新增路线图勾选。

## 复现命令

在对应主仓源码根目录，`TEST` 指向上述已按 SHA256 核对的存档测试文件；`RUST_SYSROOT` 指向同版 Rust 已安装裸目标的 sysroot。本批 compiler_builtins 文件 SHA256 为 `1946a8fe8bdf33f37e5cd891242256e3bb8d94966cd245388920923942299f23`。

```sh
set -eu
d="$(mktemp -d)"
src=src/user/first_account/lib.rs
echo "0eac932ca4bc5f61a9507c11fa6223c65960b6b45f93b3b7ca8f67361323662a  $TEST" | sha256sum -c -
rustc @sdk/targets/x86_64/rustc.rsp --sysroot "$RUST_SYSROOT" --crate-name first_account "$src" -o "$d/first_account.o"
ld.lld -m elf_x86_64 -r -static -T sdk/targets/x86_64/component.ld "$d/first_account.o" \
    "$RUST_SYSROOT"/lib/rustlib/x86_64-unknown-none/lib/libcompiler_builtins-*.rlib -o "$d/account.rel.o"
readelf -h "$d/account.rel.o"
nm -u "$d/first_account.o"
nm -u "$d/account.rel.o" > "$d/undef.txt"
test ! -s "$d/undef.txt"
for opt in 0 3; do
    rustc --edition=2021 --crate-type=rlib -D warnings --crate-name first_account "$src" \
        -C opt-level=$opt -C overflow-checks=yes -o "$d/libfirst_account.rlib"
    rustc --edition=2021 -D warnings --test "$TEST" --extern first_account="$d/libfirst_account.rlib" \
        -C opt-level=$opt -C overflow-checks=yes -o "$d/run"
    ACCOUNT_FIXTURES="$(mktemp -d /tmp/account-fixtures.XXXXXXXX)" "$d/run" --test-threads=1 --nocapture
done
```

## 关键日志与全量日志 SHA256

```text
no undefined symbols
layout=A io=23 remount=22 reached=[15, 12, 10, 8]
layout=B io=23 remount=22 reached=[15, 12, 10, 8]
layout=A resume-before-home: 17 interrupted retries
layout=A resume-before-publish: 15 interrupted retries
layout=B resume-before-home: 17 interrupted retries
layout=B resume-before-publish: 15 interrupted retries
opt-level=0: 8 passed; 0 failed
opt-level=3: 8 passed; 0 failed
```

`reached` 按中断前已执行 0、1、2、3 个持久步骤计数。完整日志不入仓。

- 初版裸对象编译成功，检查发现额外的 core 切片越界处理引用，未作为可链接组件通过：`e86b0160eea4b7515234b41486924083487e56784b9ee2adb5785c06c1f32252`。
- 改用有界逐字节复制后，裸目标静态合并及未解析符号检查通过：`74aed9ad8c9708acf28c8016cb54310304b5b0609319cc19151a9305e9df9b19`。
- 早期宿主夹具 7/7 通过：`47d94eb8940465032adfc16628e1fe8331a8fd8affc5c1d8504a99e15ecb3b84`。
- 单次写句柄、全 FF 标识拒绝、外来部署与缺失目录用例纳入后的最终双档与裸目标复验通过：`cbe9af0b862b94b97f226cd95e76898d187402d886c114401411c7a32fddf20b`。

## 主仓整合复验

精确整合树 bc4ded0519d5c633bd1be2f444dd6250ba1d8e68。Rust 1.85.1 在宿主用 -C opt-level=2 重编服务及同一夹具，临时合成 A/B 树 8/8 通过。该次随后未指定 sysroot，宿主 Rust 拒绝裸目标（E0463：找不到 core），原始日志 SHA256：bc5a4269031ec7f5c5841837c11689eedf64ee52fd4bea6184736881399d165b。接着使用与仓库 SDK 一致、已具备裸目标 core 的工具链重编，链接 ELF64 REL，nm -u 无输出，复验通过，原始日志 SHA256：ba0e51fd79e8c445d88d3a5852bf9ecf82fece8da3a1d8d25bd2aeba26abe5ea。未运行实际用户程序、访盘或验证登录，无截图。
