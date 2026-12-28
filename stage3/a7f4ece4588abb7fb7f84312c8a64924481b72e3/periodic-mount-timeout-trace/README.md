# 3A-3：挂载服务周期 READ 超时观测

2026-12-28（UTC+8）。隔离 Linux x86-64 构建容器；主仓 `a7f4ece4588abb7fb7f84312c8a64924481b72e3`，树 `fac2f8b4841242feac573161951dd948ace4999b`。功能对照 `542ec4ef1fa2f94e89449b87f05a4dd8370ef4d1`，最终在合入 WAIT SDK 后的独立 `9f74591277ba6cf397e518bde4db98b1065a0b5a` 检出重建。

- 新观测默认关闭；只有已过首读及紧跟的时钟检查、之后周期 READ 真正返回超时，且 init 失败排空后才有独立行。无额外时钟、读盘、重试、权限或凭据变化，不等于 READY 或磁盘慢。
- 宿主直接包含实际 Rust 观测模块，走 90 组状态组合及 2 组未配对/未结束输入；验证阶段 1、4、5、7、8 与自检未知 0、清理和重复排空；无介质、驱动或调度器仿真。旧首读输出从基线、开档、关档分别实际产生，24 行逐字节一致。
- 只构建未封装模板及五程序。关闭两种观测，或只开原首读观测时，基线与候选两组 `kernel.base`、`process.obj`、`reader.rs.obj` 逐字节一致；候选用同目录开→关→旧档回切。开档链接与叠加最终 main 的干净重建三件完全一致。模板仍为 650,240 B，`.mrdroot` 是只读节，逻辑 256 B/文件 512 B 全零，不是部署物。非法开档及数值的两项拒绝符合预期。
- 开始时裸目标找不到 `core`，指定已存在的同版裸机 sysroot 后重跑；UEFI、宿主仍用对应 sysroot。没有下载、接触真实数据、运行 QEMU 或固件。

## 复现

以 `baseline` 和 `candidate` 为独立检出，准备 Rust 1.85.1 宿主、UEFI、裸机 sysroot，Clang/LLD 19.1.7 及项目常规编译工具。`RUSTC` 需按目标选择其对应 sysroot。

```sh
bash build.sh baseline 1
bash build.sh candidate 1 INSTALLED_MOUNT_PERIODIC_TRACE=1
bash build.sh baseline 0
bash build.sh candidate 0 INSTALLED_MOUNT_PERIODIC_TRACE=0
bash build.sh baseline 1
bash build.sh candidate 1 INSTALLED_MOUNT_PERIODIC_TRACE=0
# 在每次关闭档构建后用 cmp 比较 kernel.base 和两个 boot/*.obj。
OBSERVER="$PWD/candidate/src/kernel/installed_mount_trace.rs" \
  rustc --edition=2021 -A dead_code -C opt-level=s \
  --cfg os_installed_mount_periodic_trace periodic.rs -o /tmp/periodic-host-test
/tmp/periodic-host-test
# 同样取基线与候选源码，去掉 cfg，运行并用 cmp 匹配输出。
```

## 关键段与日志 SHA-256

- `PASS periodic state machine: 90 combinations plus out-of-order and unfinished`；三个首读输出摘要均为 `c28271d5ef188854110a6defb080fc569b58fc228ba198ff4bd9eda0e31c64ba`。
- `PASS combined latest-main template and both objects byte-identical`；开档未封装模板 SHA-256 `5b2a4f76a4b836865b78e9e8354194a3875659b80b1c958b5943e5a43aeeaf3d`。
- 首次缺 core：`aa36f6ead08b3fd83cae681181c1d7522d47b9830fabe5773f5bf6439ccba2f6`；非法旗标依赖：`8d8dee015288d46aa8a81a30854e4474c94c28a60d9760d013dd2015b03bd94f`；非法取值：`bda43a7c33536937893184815171cbab086548ff468ebd8f87f6043c42bf6bab`。
- 开档独立构建 `9faccb3c87fddceda9526840d46917fe82ab418fb1d4b1eba4765e2da75ddf34`，最终 main 合并重建 `432dc2f7c0ce66f82f299623d013f7c3d4113cfab2a803e7b34d05c0f730cc2d`。
- 双关基线/候选 `cfe4b9767df060d0e3f985d2efb915d31cbf21b920c7cc4a6c82312a8f14205d` / `4648dc829feb30c1e86c5918e4de6476037179f5beab8faecc160942b9c05b32`；旧档基线/候选 `1ba20c879e5dc25728b42eebbdeb84227e12f0b4cef90bae19250fdd3964106f` / `170e880495ab735744ba72bf8ba4aacd1229106457673486bef5ad9c030d7e05`。

只验了宿主状态和未封装链接。未复现历史超时、未验收根卷切换、服务就绪、登录或持久性；无截图，不勾选 3A 条目。
