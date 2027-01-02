# 正式分卷存储 v2：独立格式、精确校验，未接线

日期：2027-01-03（UTC+08）。主仓 `98753d4b0d7db15ac29c82064861384bdefa7345`；受测树 `b4b94310fb2f49eb058003c55dc5bb119f8a81ea`。隔离 Linux 宿主，Rust 1.85.1；C 用 GCC/Clang 加 UBSan，另生成 x86-64 freestanding ELF 校验对象与 UEFI COFF Rust 库。

## 测试与结果

- `make -j8 BUILD=<独立目录> native-storage-split-codec native-storage-services`：独立 v2 对象通过。C 对象无外部未定义符号，Rust 对象仅使用既有 `memcpy`。不参与默认、安装、原生 v1 服务，不包含任务/READY 入口。
- `MERIDIAN_SRC=<同版工作树> bash matrix.sh`：Rust 编码、C 验证，GCC/Clang × O0/O2 四档。每档在 mountd / deviced 两个投影逐位改变完整 176 B BIND 与 184 B READ，5,760 项失配均拒绝，四档合计 23,040 项；另检查截断和额外字节、未对齐字节缓冲、v1/角色/阶段混用、原控制槽错配、序号和原绝对时间窗、错设备/队列/挂载/卷标/路由、有效最小设备边界、未确认或无 HOME 持久能力和最高有限时钟。UBSan 无报告。编码测试的声明仅是宿主合成值，不是任何正式发布者的确认。
- 当前两个 v1 ELF 与同工具链独立检出的父提交 `ba781f49b39be51bfc993ae45b6c1340fec2cc60` 构建逐字节相同（见日志关键段）。默认 `make -j8 all check` 通过，含 23 项 Python 检查。
- 审阅阶段将设备几何最小值收紧到 81 扇区（40 起始 + 8 一页 + 33 备用 GPT），复跑最终矩阵；没有用宽松几何或旧兼容格式替代。

## 未验证

未运行任何来宾、未产生 READY、未注册卷、未登录或写盘。编码和数量校验通过不等于真实设备、Root seal、HOME 持久挂载、控制槽授权、进程 READY 或登录通过。正向启动仍要求实际持锁的双盘运行期发布者和显式 v2 服务编组。历史首读超时根因不因本批改变。

## 完整日志摘要

| 日志 | SHA-256 |
| --- | --- |
| matrix | `045235926b1e0ef0ede0036de7e8a09670f8854a7f7e55f0c4727aab54b16d1c` |
| build-final | `0b61d80cb5500b9c5eb8fe60564eebd56f7820840af861989434e0c46a663d08` |
| baseline | `7f747524b06b744c912f8473e4bd81147bab4e334ae4799e5417d86861615e93` |
| same-v1 | `4bfd696a66f93783ebed26b502f5f26de512504919d97752be3507ea10e776a2` |
| codec-objects | `5d2792dcceb414c9e62f027ee69b602ab848e9d238d4ac34157d643a864678fd` |
| default | `834d1acb06d95f5f5c71354a3084e8d1f580cac82f2ca4a537a7547f48a10918` |

[检查关键段](excerpts.log)。
