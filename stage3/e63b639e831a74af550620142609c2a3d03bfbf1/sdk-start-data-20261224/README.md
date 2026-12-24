# 3A · S3-RUNTIME-1 / SDK 只读参数与环境数据

2026-12-24 UTC，本地 Linux x86-64 容器。独立验证提交 `bd69ee499b20e79c63980a36a9a59fbf9df46e11`，tree `00f4a3dc78870655bc5170153ebbb50778fb64ea`，父 `47e48f3f3cd6d307072692d27280cce9d41a0918`。仅处理调用方显式提供的合成字节；没有查询或继承宿主环境变量作为样本。

字节归档新增独立成员 `start_data.o`。8 字节小端前缀无指针，含前缀总长不超过 4096，参数和环境各至多 64 项，名称至多 64 字节。名称按无符号字节序严格递增，只保留前一项即可线性拒绝乱序和重复。命中也须验完剩余记录，失败不返回部分范围。三语言行尾模板的新调用取唯一正文参数（即使是空串），没有参数时才取同一块的 `LINES_TEXT`；然后沿用 C17、C++17、Rust no_std 转换与清理。

## 结果

- 两份干净检出独立制作 SDK，复制到含中文和空格的新目录。两轮 69 个 SDK 文件（含对象）、5 个模板对象、28 个交叉编译检查对象各组逐文件相同。独立模板、手工 sysroot、pkgconf sysroot 的 normalize.o 一致。三种语言分别及合并后检查 ELF64 x86-64 ET_REL，入口、程序头数均为 0，nm -u 无未定义符号。Rust 两项非法借用按预期被拒绝。
- 每轮用 **Linux 宿主** 重编并实际调用 Clang 优化版、GCC ASan/UBSan 版；Rust 未插桩，未启用 LSan。下列为每个版本的次数，不跨轮相加。C、C++、Rust 裸接口各 121,654 次按序号、144,740 次按名称查询，另有 352,700 次 Rust 借用检查。覆盖 65,535 个非 v1 版本、65×65 合法计数组合、4,096 组固定种子合成输入、16,684 个显式无效样本，含 4096 字节满块在 8..4095 处逐字节截断（保留或修改声明总长）、重复键、坏尾、内嵌 NUL、非对齐块、空值和 SIZE_MAX 序号。
- 原入口 6,687 组、新入口 25,011 组主调用，另核对两入口的失败与清理：8,207 次目标差一个字节均不写目标；8,356 次临时区不足或无效，及 23,342 次无效主调用均未发布正文。完整执行文档中的旧调用与参数、默认值两种新调用。详见节选。
- 同目录从父版本增量升级与洁净制作一致。字节归档 3,806→6,174 B，原 6 个符号、2 个老成员、头文件及旧绑定不变，旧三对象仅按原方式重链仍与旧 normalize.o 逐字相同。旧包缺少 start_data_abi，版本检查拒绝；绕过版本查询的错配对照留下两个未定义引用，模板显式检查拒绝交付。单独强制重编新源码或新头只重编 start_data.o，交付散列不变。
- 默认系统与独立 arena、scope 的固定版本构建**计划**逐字相同。此项没有执行内核、介质或 QEMU 验证；裸目标只静态合并，未运行用户 ELF。不是进程入口、环境继承、权限检查、正式系统 ABI 或完整 libc。未关闭 S3-RUNTIME / S3-SDK / 3A。

## 环境与命令

GNU Make 4.4.1、GNU ar / nm / readelf 2.44、Clang / Clang++ / LLD 19.1.7、GCC / G++ 14.2.0、pkgconf 1.8.1、rustc 1.85.1，目标为 x86_64-unknown-none-elf 与 Rust x86_64-unknown-none。已缓存同版本官方 Rust 目标组件 SHA256：`2c0089a7c495093801bb0b6edce9e36606ad797d9fdca8f0b9c20d020dc9560f`。制作不用 Rust；使用时 BARE 指向该目标的 rustc。裸链接按 sdk/SYSROOT.md 和 sdk/examples/lines/README.md。后两条是仓库外本地夹具命令，不是产品目标。

```sh
make -j1 BUILD="$dir/build" SDK_AR=ar RUSTC=/unavailable/rustc sdk sdk-dist sdk-lines sdk-sysroot
make -j1 -C "$copied_lines" RUSTC="$BARE"
pkgconf --env-only --variable=start_data_abi meridian-bytes
readelf -h out/normalize.o
nm -u out/normalize.o
make -n -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
nice -n 19 bash clean.sh
nice -n 19 bash pair.sh paired
```

## 预跑中的失败

- dry-host：私有 Rust 夹具模块在 -D warnings 下有 8 个未使用常量，改为公开模块。dry-host2：Clang 通过，GCC 拒绝测试断言的有符号/无符号比较，改为显式转换后重跑两套。未降低告警等级。
- dry-bare：初次拷贝早于文档第二个 C 示例，提取器只找到一段并中止。按最终文档重新制作副本，两个示例均编译、链接并在宿主验证。原始失败与后续通过日志仅留散列和节选。
