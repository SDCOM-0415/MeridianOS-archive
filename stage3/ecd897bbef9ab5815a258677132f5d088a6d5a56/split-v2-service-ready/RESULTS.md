# 正式双盘存储 v2：独立接收端的 READY/STOP 协议

日期：2027-01-03（UTC+08）；主仓 `ecd897bbef9ab5815a258677132f5d088a6d5a56`；受测树 `44311ee6585bd5014585a5c0d9d3ed50c0cd7f37`。隔离 Linux 宿主，Rust 1.85.1 提供同版测试帧；Clang 19/ld.lld 19 构建 freestanding 原生 ELF。GCC/Clang 分别编译带 UBSan 的宿主对象，链接环境已有的 GCC UBSan 运行库。

## 测试与结果

1. `make -j8 BUILD=<独立目录> native-storage-split-services`：只生成独立的 `mountd-split-v2` 和 `deviced-split-v2` 两个静态 ELF；保留原 D-028 入口，区分原启动名，并只识别 `ready-v2` / `stop-v2`。链接结果无动态解释器/重定位/可写 LOAD 段，未生成任一 v1 ELF，没有进入默认、已安装或 Live 清单。旧 v1 两个 ELF 另行比对通过，逐字节未变。
2. `MERIDIAN_SRC=<同版源码> bash matrix.sh`：真实 v2 C 入口和解码器通过模拟原生调用层运行；GCC、Clang × O0、O2 × 两角色，每组 408 条脚本，共 3,264/3,264。每个脚本检查完整操作序列、句柄、长度、原截止、字节和调用次数。覆盖无效入口、额外能力、PID/槽不符、全部 176 种短绑定、全部 184 种短观察、超长、v1/错角色、错卷、迟到/逆序时钟、错误/失联、初次及后续取消、CLOSED 与原 STOP 的区分、旧 token、READY 短答与无重试、第二次取样不得再发 READY。无 WRITE 调用；可接受 INFO 同时提供独立错误槽的 WRITE 位，但不会使用它。
3. 默认 `make -j8 all check` 通过（含 23 个 Python 检查）。早期 freestanding 链接因隐式编译器 memset 未定义失败，改用现有 SDK 后通过；早期 Clang 宿主矩阵因缺 Clang UBSan 运行库失败，保留指纹并改为分别编译后用已安装的 UBSan 链接，最终矩阵通过。未计早期失败为通过。

## 范围

在宿主中观察到的是两个接收端对模拟原生请求的行为，不是真实内核提交、init 实收、已安装来宾、普通登录或 HOME 持久化。当前内核的 v1 BIND/READ/READY 不会被接收端用作降级路径。实际 v2 编组还须有独立可写 HOME 和原 ROOT 封存的真实发布源，挂接实际任务、原停泊票与终端控制方向，并对发送及监督者实收再次核对同一发布、原 READ 截止和撤销。未运行 QEMU，未生成 ISO，未改 tag/Release。

## 完整日志指纹

| 日志 | SHA-256 |
| --- | --- |
| first-build | `07d7b45dfce8cf4da974cd3bf1a27cd870706357da986777f2348931254fc99a` |
| first-matrix | `c6f76802f9867312efa88276ad8507254fef8d126b0edb544287c9922fac416d` |
| matrix | `d3bb55ea465d2a1f2f0a86dfb0059f6ed7a65b0b24e6284bee912f4b03e9fc5d` |
| build | `3c6164b83fcb0ef9040c4027ee6e0e9a48c999eaf6adb0b9bb05b8e3161c0a10` |
| split-only | `81be3cedf4c0a4a9ac2e495a758357e6720834d74838c3ad1f48a6f551a94b20` |
| artifacts | `900d7cf96a148338c4048d7372b0e13b1676ea8af63806c8cc54eade67321e4c` |
| default | `e416528c626fd462bcadd8286e4a2e9793b66ff67d3cc436dd5cd4e44710e05b` |

[关键日志段](excerpts.log)。
