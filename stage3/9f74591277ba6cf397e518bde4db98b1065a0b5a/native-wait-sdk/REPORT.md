# 3A-2 / S3-RUNTIME-2：WAIT 请求和有限 tick 截止（仅宿主与静态验证）

2026-12-28（UTC+8），主仓 `9f74591277ba6cf397e518bde4db98b1065a0b5a`，候选树 `646e20f1e5ac42b8bcad1510dc2310cd07b68dc1`，对照 `542ec4ef1fa2f94e89449b87f05a4dd8370ef4d1`。Linux x86-64 隔离构建容器，GCC/G++ 14.2.0、Clang/Clang++/LLD 19.1.7、Rust 1.85.1。仅比较纯值，不调用硬件门、启动用户进程或安装系统；未运行 QEMU，无截图。

## 复现方式

将干净的对照/候选检出命名为相邻的 `baseline/` 和 `src/`，本记录附带的测试源码置于二者父目录。PATH 的 `rustc` 具备宿主和 x86_64-unknown-uefi 目标；`RUSTC` 指向具备 x86_64-unknown-none core 的同版编译器。两次构建均使用默认其余选项。不要在宿主运行生成的目标 ELF。

```sh
(cd baseline && make -j2 sdk-dist native-init native-mrdsh-command native-mrdsh-ipc)
(cd src && make -j2 sdk-dist native-init native-mrdsh-command native-mrdsh-ipc)
(cd src && bash ../verify.sh && python3 -I -B ../proof.py)
bash codecs.sh
bash co-object.sh
```

## 核对口径

- `verify.sh` 取实际分发的 C/C++ 头和 Rust 绑定，链接未改动的内核 `os_native_decode_v1` 和 `os_native_reply_valid_v1`。GCC/G++ `-O2` + UBSan 和 Clang/Clang++ `-Oz`，各配合 Rust `-O2` / `-Oz`；原生编解码器 HOSTNAME、MONOTONIC_NS 同关/同开。每档 C 或 C++ 与 Rust 在同次执行中比对，重复用例不当成不同场景。
- 有限跨度按 128 位数学和单独判定，覆盖原 tick 为零或已饱和、零跨度、恰落在无期限哨兵的前一拍/当拍/后一拍、加法溢出、失败回包和空输出。另调用不涉及进程态的调度器 `os_join_step_v1` 纯函数对照前一拍、相等、后一拍和已经退出优先；这是**独立线程 JOIN 规则**，不是进程 WAIT 的实际挂起、调度或唤醒测试。
- WAIT 交叉枚举 INFO 低六位、附加未知高位、各类错误状态、零 PID、含最高位的 PID、轮询、有限和无限截止；失败不改 C/C++ 输出，Rust 返回 None。成功请求比对全部五字和解码后的每个字段。对正常高位退出码、受控终止、故障、轮询未就绪、超时、取消和 RETRY 比对现有解码与返回形状。回包形状符合不证明真实授权、操作完成或退出已消费。

## 结果与范围

- 最终候选每档关键输出：`PASS spans=2584 finite=174 request=64512 accepted=216 reply=1800`。前两项为 2,584 个跨度用例中有 174 个可转换，第三、四项为 64,512 个请求用例中有 216 个合格，另核对 1,800 个回复。不同编译和开关档重复相同场景。不以这些数折算真实进程运行或路线图勾选。
- 静态检查 `make sdk-dist` 分发 17 件，只有 `include/meridian/native.h`、`share/meridian/rust/native_v1.rs`、`share/meridian/BUILDING.md` 改变。原字节库、`native-init/init`、`native-mrdsh-command/mrdsh`、`native-mrdsh-ipc/mrdsh` 逐字节未改。文档 92 处相对路径目标及代码围栏通过。
- **试版差异和修正**：第一版树 `921d79579fc66e5f8be39c104181583ccb948d2a` 的 16 档功能核对通过，但独立 Rust `-Oz` Linux 编解码器对象比对失败。未使用的 `Reply::wait_request` 仍产生额外 59 B 函数，整个对象从 5,544 B 增至 5,768 B。两项助手补同模块既有的 `#[inline]` 后重新检出并重建。最终 `codecs.sh` 实测 Linux、UEFI、none 三目标 × 双查询同关/同开共 6 对 `-Oz` 编解码器对象均逐字节一致；`co-object.sh` 按仓库 `PROCESS_TASKS=1 NATIVE_CONTEXT=1` 构建的 `process.rs.obj` 和 `native_abi.rs.obj` 也均未改变。未比对整机镜像、签发或部署产物。
- 不改变 D-028 五字布局、原始请求、生命周期、调度或执行许可。这是 SDK 请求构造子项，没有确认或修复调度器缺陷。没有来宾抢占、IPC 或普通用户登录的新证据。

最终 16 档全部通过。裸目标三语言组合仅静态链接，未执行：

`PASS freestanding C/C++/Rust, no undefined symbols or syscall instructions`

## 完整日志与对象 SHA-256

```text
5c49d0adf38786dc7daa2e61d5e7926cd13389763a8cf1a4933f874df97a15e3  baseline.log
fec1e8eb68c6acba4ed345d306651149224f9d9f25922a485a687f8acaa924c5  candidate-v1.log
9ed7424b24435a657c38fb6a3548d0cc5724003465982c7a7890cf5c3444444b  proof-v1.log
0437e2197f03fc35d79bb9ea1f1de9fd3fa589b6f41189688b791c91205d9964  codecs-v1.log
4e2313595be6b6fd5558e82589e7778a1a48f17e7f606472bc7802f9ca94adce  matrix-v1.log
4c0ea7b36cac862e09329ccde94dfe43cf9c56fc1309de22aac250f2431b9806  candidate.log
9ed7424b24435a657c38fb6a3548d0cc5724003465982c7a7890cf5c3444444b  proof.log
4e2313595be6b6fd5558e82589e7778a1a48f17e7f606472bc7802f9ca94adce  matrix.log
65c7e067553f652bda69ee1dfb07282a7205d4a63d689b17b673359004232d92  codecs.log
9dbcaa55388b4fb61f80086227b67408be97dac5d2bd1524827672df90232275  co-object.log

b2b1d96afb395fc123200c3560bd347a05f69a61458fa110897c2df603974cfd  src/build/obj/src/kernel/process.rs.obj
83aee37f9e376aaff6f5350809994e46a826fa3f4699e3973d2825ac7f4bc030  src/build/obj/src/kernel/native_abi.rs.obj

SDK 变更文件（候选）
c22fe46e8f880e27801a99881035c0640e9a1f519f699e343e4df89f8e920bbb  include/meridian/native.h
89d8b2f321718e123f4095a65cf0db3bb5dfa5763957d210548f11107879c156  share/meridian/rust/native_v1.rs
d77c03809a4e8c9caef95cf64bb0312fdf12d74f50c84ca26703438f1a29a559  share/meridian/BUILDING.md
```

根代理独立检出和应用最终补丁，确认相同 Git 树并重跑全矩阵；全量日志与子代理矩阵逐字节相同（SHA-256 `4e2313595be6b6fd5558e82589e7778a1a48f17e7f606472bc7802f9ca94adce`）。
