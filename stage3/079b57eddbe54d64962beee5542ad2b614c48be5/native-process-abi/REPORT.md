# 原生进程 v1 调用字与启动数据：宿主验收

2026-12-26，主仓提交 `079b57eddbe54d64962beee5542ad2b614c48be5`。候选基线 `07fd511ad4407e57f64e889e2d41a17a5573f3a2`，七文件候选树 `893aefe90d9f51834e28c4d33c7e664ab3d6673b`。先对相同的六个代码/分发文件执行 SDK、调用及跨语言测试，再加入独立规范并在新检出重放补丁，复核树、文档、离线布局和默认构建。环境：Linux x86-64 容器，GCC/G++ 14.2、Clang/Clang++/LLD 19.1.7、Rust 1.85.1。宿主测试，无虚拟化加速或截图。

**结果：仅编解码、SDK 分发和构建通过。** 没有执行布局文件，没有运行 QEMU，未验证公开硬件入口、用户映射与访问控制、实际用户抢占/IPC/等待、服务或登录。编解码器不在默认镜像中；构建结果不是来宾验收。

- `git diff --cached --check` 通过。两轮文档检查均通过，复检覆盖 12 个本地链接、11 个操作与 17 个状态。
- `rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C no-vectorize-loops -C no-vectorize-slp -C no-redzone=yes -C opt-level=<2|z> --target <target> src/kernel/native_abi.rs`：Linux、UEFI、none 三个 x86-64 目标均通过，六个对象的 `nm -u` 仅有 memcpy。独立输出目录下 `make -j2 sdk sdk-dist sdk-sysroot sdk-lines` 通过，四份 C 头、三份 Rust 文件逐字节一致。
- C17 数据往返：GCC -O1 ASan+UBSan 与 Clang -Oz 分别链接 Linux Rust O2、Oz 对象及 SDK 的 start_data/start_pack/bytes。各自输出 `PASS plans=8241 replies=284639 entries=8249 unchanged-failures=4134`。含 11–4096 B 所有有效长度、参数/环境数量组合、精确容量、格式/容量错误不改输出。消毒器仅覆盖 GCC 编译的 C 部分；不把形状验证当作授权。
- GCC/G++、Clang/Clang++ 分别与 Rust 互调，均通过 11 个调用、270 个等待返回和 20,440 个入口头组合。按 SDK 的 clang/cxx/rustc 参数和 component.ld 生成三语言 ELF REL，入口和程序头数为 0，`nm -u` 无输出。按 SDK 的 layout.ld 做独立只读布局验证，选 C++ 函数地址仅作格式字段：`PASS read-only ELF plan: bytes=5566 loads=2 pages=2, R/RX; not executed`。使用现有静态 ELF 解析器，不映射、不运行。
- 初次直接调用本地构建辅助文件返回 `Permission denied`（126，未进入 make，未生成构建日志）。改用 Bash 执行，在没有既有 build 的新检出按固定版本缓存构建：`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。结果 `Ran 23 tests ... OK`、`BUILD_PASS`；普通 PE 476672 B，Live PE 1019392 B，距上限 12288 B。ISO 和 USB 分别 20260864 B、67108864 B，不存入证据仓。

全量日志 SHA-256（不上传原始日志或构建产物）：

| 项目 | SHA-256 |
| --- | --- |
| 独立编译、SDK | `3ff6bbb4a3787db57ca2d746365cf84f98f51edb93a124c696cab9d334cb3ed1` |
| C17 往返 | `f216ae1fa7948eed19cdcd7929a8ce6bb868f598703e1a6306285131beec5da5` |
| 三语言 | `f7721091de7888f52991e0d2ab9b749bb3b07833f1e8f0c23ed9f079bf8bde69` |
| ELF 离线布局 | `a4f29441a0fe569fbc0a92d8f9e505548121f68e4f28ba39fc3437c8c0ed7358` |
| 文档初检 | `edff6e228a9e5736a88419c7a13bc2941b5faa6cf0e8ee4040c424348e2bf87c` |
| 文档复检 | `bb16b6440bb7ab216bf623fde870595c9e3820d3292a482a1a630811b77bdac8` |
| 默认构建 | `8e528b1563d8a547658db574a35d52f6a858d98c127f35ad7a3ae4d40f3dce33` |

## 主仓整合复验

精确落地主仓树 ae0df759224b42a594d99f25f25ae053ccae366d 含已归档的离线根卷工具和新增文档引用。Rust/C++/C SDK 分发与干净 make all check iso usb 通过（23 个 Python 工具测试通过），BIOS Live PE 1,019,392 B，ISO 与 USB 的完整摘要分别为 e9aea49eb0cb6918475334f00a2d4bf045ece670cd4f608d0af082bd2f20b580 和 1eaec765b1ff1696baf9bcf3ffc20f76f8588044c12b9604082a05542e2609ab，和此前根卷工具批次相同。无来宾运行。
构建日志 SHA256：d49e95a0eb4d573d1aec9985cb41756180597bfa37da900fa0152632d34874a6。SDK 命令 make sdk sdk-dist sdk-sysroot sdk-lines，完整日志 SHA256：e3e570625be459c77b140075a01ffb1402dfbc95bfa5a3c0d38445c446dc3ecd。
