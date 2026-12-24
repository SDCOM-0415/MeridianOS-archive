# 3A-3：宿主根文件树预览

2026-12-24 UTC。主仓基线 11b7fd025356b682b4e507009126e291b3e5e5ad。集成父树 2783d3e9b72f906a934adc169317819cf73a2f40，候选树 7c2928098354beb47db020b2cf619c912fdcce81。Debian 13 x86-64 隔离容器，GNU Make 4.4.1、coreutils 9.7、GCC 14.2、Rust 1.85.1。全为离线宿主测试，单任务，无客机、挂载或安装。

## 测试与结果

- 两份不同路径的空白检出分别核对 303 个文件的 Git 对象。各跑 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 root-layout`。两次输出 1,229 B 逐字相同，SHA-256 均为 `c3de8bc889353443e5ad5f9dd2d711958bce652a6d434979d53a4ed5a0985a3c`。目录与文件均为规划，未在宿主创建报告中的绝对路径。
- 宿主独立核对 25 个目录、3 项数据的父子关系、目标唯一性、角色、建议模式和输入摘要。默认文本 41 B，许可 11,358 B。父版 `make -j1 VERSION=dev live-resources` 的 RSC 与本次完全一致，37,978 B，SHA-256 `01ca32cada38ebfa2ba9a3da49a354f34f5d58400a823b55df0da8454304d88c`。
- 早期同代码树 1b5b8a8f708f9ac595679d48ceef189cfbee58f0（与最终树只差设计文档一处限制说明）另跑 `make -j1 VERSION=dev root-layout`。省略可复现开关、更换 BUILD=alternate-out 均同内容。VERSION=v0.2.0 只影响版本行，TIME_ZONES=1 只改变 tty 数据行，恢复默认则复原。报告目标为链接时换掉链接，未改变链接指向的测试哨兵。
- 10 组按预期拒绝：非法版本、超长版本、SHELL_LOCALE=0、默认文件缺失或是链接、空许可、RSC 截断/改字节/尾随字节、目标已为目录。旧报告或已有目录内容未变，无临时报告残留。最终树另验版本长度 48 通过，49 拒绝，切回 dev 成功。
- 宿主独立夹具：`rustc --edition=2021 --crate-type=lib --emit=obj -C panic=abort -C opt-level=2 --cfg os_config_import src/kernel/config.rs` 与现有 C 文本解析器链接，GCC C17 -O1 -fsanitize=address,undefined，关闭 LSan。验证默认值、逐字节截断和 NUL、尾空行、内存发布与旧代次拒绝。服务上下文由夹具提供；不含真实 RAMFS 导入和持久化。
- 父版和新代码的 `make -n -j1 VERSION=dev all check iso usb` 只差检出位置所致的一处测试 PYTHONPATH；`make -n -j1 VERSION=dev LIVE_RESOURCES=1 iso usb` 命令逐字相同。仅比较命令，不等于构建或启动验收。另核对 6 个新增文档链接、勾选状态和 `git diff --cached --check`。

## 首轮失败与关键段

首轮 model01 把两条含不同检出根的绝对 PYTHONPATH 直接比较，报 `AssertionError`，逐行复核后只归一化该字段重跑 model02。首轮 config01 使用 Clang 19，链接器找不到 `libclang_rt.asan_static.a` 和 `libclang_rt.asan.a`，改用本机 GCC 同一检查器组合后通过。未改产品掩盖上述错误。

```text
mrd-resource: check failed: invalid data
root-layout: expected a regular, nonempty src/resources/defaults.conf
PASS existing C text parser and Rust defaults agree on 41 bytes. 83 invalid inputs, publication and stale generation checked; service context stub, host memory only.
PASS two clean inputs, identical 1,229 B report and same RSC bytes as parent. VERSION lengths 48 allowed, 49 refused; prior report held, normal rebuild recovered.
```

原日志仅保留摘要和结论，见 [索引](root-layout-logs.tsv)。未生成系统镜像或实际根卷，不加载配置、执行程序或应用权限；不代表 S3-BOOT 验收。
