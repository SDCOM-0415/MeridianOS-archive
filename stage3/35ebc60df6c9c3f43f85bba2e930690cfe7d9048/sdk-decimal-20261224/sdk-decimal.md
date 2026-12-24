# 3A / SDK：有界十进制转换

2026-12-24 UTC（北京时间 12 月 25 日）。产品树 `47efa1d1987c8fbfe82f916aa8efef501c00b90b`，本地构建提交 `bb7368e82c6fb5f914b8ccbd2424ea9073db3f65`，基线公开提交 `e08055696f1f66c79880fa7f99dd2931fc0a74d0`。证据目录以实际公开同树提交为准。本批不新增系统运行时入口。

## 产品变更

字节归档附加独立 `decimal.o`，导出 `meridian_parse_u64_dec_v1` / `meridian_parse_i64_dec_v1`。C/C++ 与 Rust `no_std` 共用 16 B 结果布局；成功/无效值沿用 SDK 常见数值 0/1，新增本接口的语法 2、范围 3。有效输入为 1–64 字节纯 ASCII 数字，有符号允许单个开头的负号、负零。前导零可用，拒绝正号、空白、NUL、后缀及非 ASCII。无效长度/空指针不读；溢出后继续检查语法，坏语法优先。失败值为零，保留字段始终为零。无 errno、地区设置、堆、系统调用或内核改动。

## 复验

- Debian 13 x86-64；固定 Clang/LLD 19.1.7、Rust 1.85.1、GNU ar，Rust 裸目标使用已存在的 x86-64-unknown-none core。两个不同路径的私有干净检出执行 `nice -n19 make --no-print-directory -j1 sdk sdk-dist sdk-lines sdk-sysroot`，四套分发目录逐字节一致。控制组在相同环境重建变更前树。
- 真三语宿主静态链接：C17、C++17 和 Rust `no_std` 对象链接同一个 SDK 归档，独立宿主程序执行 77,825 个 Python 任意精度参考例。参考用全字段 ASCII 数字语法再用整数阈值独立判断；包含短字符组合穷举、全部 256 种尾/首字节、带溢出前缀的错字节、整数最值邻域、64/65 B、NULL＋多长度、固定种子随机记录。73,364 条可读用例均分别紧贴前/后不可读页，每次三语调用检查返回值、状态和保留字，另安全检查 NULL＋SIZE_MAX。GCC ASan/UBSan 单独以原产品 C 源插桩复跑同一用例，通过。
- 真实数据路径：C 取显式 start_data 块的 COUNT 值，C/C++ 各消费同一非 NUL 有界片段；Rust 通过借用包装独立取值转换。位于块末尾的 `064` 三路均等于 64，缩短一字节的块拒绝。没有使用运行时环境变量。
- 将 SDK sysroot 复制到带空格及中文的新目录，用随包 rsp 与 Clang 的 `--sysroot` 编译 C17/C++17，以固定目标 core 和 rsp 编译 Rust，执行 `ld.lld -m elf_x86_64 -r -static -T component.ld`。封闭 ELF64 ET_REL，无未定义符号、无动态链接器或初始化段；只出现两 API 与三个测试适配入口。pkgconf 可从新树查询 `decimal_abi=1`，旧树无该字段，主版本仍为 1。
- 三个旧 bytes 对象及它们的归档成员、新旧可搬迁三语模板的 `normalize.o` 和 `libexample_lines_v1.a` 逐字节一致，旧模板不抽取 decimal 成员。默认 `make -n all iso usb` 输出相同（仅比较构建计划，不是启动/镜像实测）。
- 两次失败是仓外测试装配问题：首次将所有公开 Rust 声明放进私有模块却按未用声明告警拒绝；第二次改为公开模块，宿主用例已全过，裸目标检查抓到两条多余 Rust 适配出口。最终测试只在外部适配私有模块内允许未使用声明，不改产品源；保留两个失败日志摘要。

未启动 QEMU，未生成或运行本批 MeridianOS 用户程序。宿主可执行测试与裸目标 ET_REL 链接不同；不代表完整 libc、用户态、ABI 里程碑或 3A 已验收。
