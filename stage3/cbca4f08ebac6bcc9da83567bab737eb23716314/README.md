# Meridian OS：维护 TTY Tab 对照
- 主仓基线：`572a03b29d292e8d4e5d95cf5945f6181a9e5ab0`，本地等价 `6c166525baa11fbe1717e809804d955320f45614`，tree `8284abef91692653cf28cd3cf28bd4db3f5d2597`。
- 验收候选：`f9f8a2de00b876ba502d32b8735626edd6eb2b6b`，tree `3ff914e59e7851d3c48dba55cc20ab29db540ebc`。
- 基线真实 SeaBIOS：维护 TTY 已在 `/Alpha`，其中只有一个候选目录 `Nest/`；在绝对路径 `cat |/separate` 的分隔符前按 Tab（竖线只是光标示意），被意外改为相对路径 `cat Nest/|separate`。对照测试只观察草稿与像素，不执行变更后的命令。宿主同样观察到这个编辑边界。
- 候选不改已有完成语义，只在已有斜杠前恰为零长度的成分时跳过候选，保留绝对路径及重复分隔符。未改启动、路径解析和权限。
- 可复现命令与各结果见最终归档。本检查点不宣称双固件候选通过。

## 验收结果（2026-12-23 UTC）

- x86-64 Debian 13 隔离容器，QEMU 10.0.13 TCG（通过 QMP 核实 KVM 未启用），Q35、一核、256 MiB、无网卡。固件 SeaBIOS/VBE 1024×768、OVMF/GOP 1280×800；Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03。固件校验值与工具详见 `build/tools.log`。
- 纯净默认构建 `make all check iso`、无 Shell 可选工具/文件/语言/安装模块的 `make all check` 各通过 23 个固定脚本测试及相应内核宿主测试，默认 `make smoke` 两种固件通过；生成双 El Torito ISO。存档工具固定 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，Make 核验逐文件校验值。Stock smoke 按上游原样执行测试盘写回恢复及独立的故意 #UD，与以下零写 Live 验收分开。
- 宿主以同产品 C Shell/TTY 和 Rust 输入/RAMFS 对象运行 ASan/UBSan（宿主提供内核服务桩，ASan LeakSanitizer 未启用）：4 组完整用例加前导斜杠单独回归通过；基线同一窄场景失败并留下准确草稿。
- 双固件实际 Live 各 34 项断言，裁剪固件各 3 项断言。覆盖两类真实输入（COM1 UART 与 QMP PS/2）、唯一命令/文件、歧义列候选不执行、已完整和无匹配、命令和路径中段、目录末尾斜杠、两个 VT 的独立目录及草稿、光标方向键与 Home/End、Up→Down 还原位置、Ctrl+C、回显关闭与 UTF-8 输出回归、127 字节裁剪时无半更新、仅补全文件操作数。输出的中英文等既有模式没有更改。宿主另外检查恰好填满 127 字节和大目录换行列表。
- 各固件 Live ISO 只读，另附一份可丢弃的合成测试盘副本；每次测试 QMP 两块介质写入字节、写操作、flush 均为 0，开关机前后 SHA-256 一致。OVMF 固件变量镜像是隔离临时副本，不属于受测系统卷。没有真机、持久 FAT32 DATA、本地用户态 Shell、GUI、KVM 或生产磁盘的新增验收。
- 代表截图：`failures/bios-baseline-{before,after}-leading-slash.png` 是QEMU 实测的旧路径变化；`guest/{bios,uefi}-live-{before,after}-leading-slash.png` 在候选前后逐像素相同。同名 `ambiguous-file`、`vt1-own-directory`、`vt2-own-directory` 及 `completed-draft-{before,after}-history` 是真正 QMP 截帧转 PNG，非制造的示意图。日志在 COM1、COM2、QMP、测试脚本输出与逐项 JSON 中分别保留。
- 留存的夹具首次失败不计产品失败：宿主帮助/UTF-8 断言初稿及 QEMU 日志 CRLF 偏移、遗漏 `hostname`、把行内差分回显按整行断言；随后按实际终端语义收紧，最终全量重跑。唯一产品缺陷是已单独复核的基线前导斜杠编辑问题。

## 复现

准备具备上方同版本工具的本地容器，并按 `AGENTS.md` 备好 Make 验证的固定存档脚本缓存。将本证据解包到主仓外，设置 `E` 为其绝对位置；设置 `CACHE` 为固定脚本缓存，`RUN` 为新的外置复现目录。使用一份候选的干净 Git 工作树，下面只改生成物（工作树需为同树；历史官方提交的 SHA 会由维护者写入档案路径）。

```sh
bash "$E/tools/build.sh" "$RUN" "$CACHE"
bash "$E/tools/host.sh" build "$RUN/host" full
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 "$RUN/host/host-test" root-only
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build" live
done
for fw in bios uefi; do
  python3 -B "$E/tools/guest.py" "$RUN/guest" "$fw" "$PWD/build/cut" cut
done
```

要复核基线，在单独的干净 `8284abef...` 同树检出中运行同样的固定脚本缓存准备与 `make all check iso`，然后执行 `bash "$E/tools/host.sh" build "$RUN/base-host" root-only`（预期失败，退出 1），以及 `python3 -B "$E/tools/guest.py" "$RUN/baseline" bios "$PWD/build" baseline`（预期报告观察到草稿由绝对变成相对，不执行草稿，仍能正常关机）。最后可在证据解包目录用 `sha256sum -c CONTENTS.sha256` 与 `python3 -B tools/audit.py` 重读。本包不含 ISO、磁盘、工具链、主仓测试副本或凭据。
