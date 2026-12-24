# 3A-3：接收端离线核对暂存资料

主仓 [`07725875d1072a864ebfc6e63cea8c4cf46efbd3`](https://github.com/KSL-SERVER/MeridianOS/commit/07725875d1072a864ebfc6e63cea8c4cf46efbd3) 与被测候选同树，六个变更文件已逐一复核 Git blob。

2026-12-24 UTC。冻结复核 18:01:18–18:01:42。被测本地提交 `15f88de7b4f9ea2431f9467b7c57e134c093cef6`，tree `5f1ed969e725536c401ec1ef9f088060ba36462e`，父 `9be3859cac2cca4c88d3b270118919e9c2f52782`。六个变更文件的基准 blob 均与公开 `aa53eb53b14528971d26f66770c629829b916ed0` 一致。Debian 13.7 x86-64 容器，GNU Make 4.4.1、dash、coreutils 9.7、findutils 4.10.0、grep 3.11、diffutils 3.10；仓外记录器 Python 3.12.16。仅宿主，无固件、QEMU、挂载或向系统介质写入的测试。

## 操作与信任边界

从独立可信发布或传递渠道取得版本和 `root-layout.tsv` 的摘要，资料保持原模式放进 `build/root-stage/<摘要>`。不要用收到的目录名、同目录自报摘要或对收到的树现算的摘要作为信任依据。两个值只由环境传入：

```sh
VERSION=dev ROOT_STAGE_SHA256="$trusted_sha256" make root-stage-check
```

使用先前已核对的三项非程序资料，dev 输入：配置 41 B、TTY 37,978 B、许可 11,358 B。预览 1,229 B，25 个目录是规划，实际六个资料目录。仅在可信检出与受控本地目录检查。封装目录 0700、资料目录 0755、配置 0644、TTY 和许可及清单 0444；检查类型、普通文件单链接、同宿主设备/属主/组。用独立摘要比对实际预览，再从显式版本和固定三路径按真实长度、模式及内容摘要重建规范行，全文逐字节比较。预览里的 0:0 是目标建议值，未改变宿主身份或授予权限。未从清单提取任何文件操作路径。

## 冻结结果

125 例，每例普通模式和 `--trace` 各一次：10 次符合预期的成功，240 次预期非零，意外结果 0。以 `make -j1 -I <可信检出> -f <可信检出>/Makefile root-stage-check` 在含空格和中文的收件目录中运行；仅提供 GNU `cmp/find/grep/sha256sum/stat/wc` 的 PATH，绝对路径启动 Make。通过解析的跟踪均只更新同一个无依赖检查目标；其余在解析阶段拒绝。不需要编译器、生成的资源检查程序、Git、下载或重建。另在只有两份 Make 文本与收件资料的两个目录照录上面一行，正常和缺件分别返回 0、2。

- 正例：dev、v0.4.1、48 字符版本、已有不可作 Make 语法读取的旧 .d、继承介质选项。未调用生产者。
- 分别改动三个文件，或同时改内容与自报摘要保留原目录，均拒绝；改成新目录名、仅保留正确目录名却交付别的版本也拒绝。覆盖缺件、多件、隐藏及换行名、同数异名、链接、错类型/模式、长度和空文件。未为试验更改宿主 UID/GID。
- 16 个畸形预览单独按畸形字节重算测试键，以便越过首层摘要对照；重复/换序、建议 UID/GID、错类型、路径点段、前导零、控制字节和尾部歧义等仍拒绝。这不表示能识别来自不可信渠道的一套自洽替换。
- 38 组独立原始字面值覆盖前导空格、制表/换行、引号、美元符、通配及变量拼接，分别在版本或摘要语法检查中拒绝。只用惰性变量引用、纯 Make 内建哨兵等，不提供外部命令；未发生变量再展开。另验无参数、命令行和环境混用、组合目标、改 BUILD 等拒绝。

```text
root-stage-check: dev c3de8bc889353443e5ad5f9dd2d711958bce652a6d434979d53a4ed5a0985a3c
root-stage-check: unexpected entries, type, mode, links or ownership
root-stage-check: preview digest mismatch
root-stage-check: version, layout or contents differ
```

冻结矩阵监测收件、工具和 Make 文本所在的 572 个目录，inotify 零内容修改、属性修改、可写关闭、移动、新增或删除事件；前后路径、类型、模式、链接、inode、属主/组、大小、mtime/ctime 和文件内容摘要一致。未计 atime，读取可能更新访问时间。容器拒绝 ptrace，以上不是系统调用审计，不保证并发替换安全、来源签名或快照原子性。不重复执行 TTY 生成器，不验证启动、安装、真实根卷或完整 3A。

## 兼容对照与失败记录

基准与候选用 `make -n --print-data-base version-force` 核对默认目标及 10 个选项字段，以 `make -n` 对照版本头、root-layout 和 live-resources 的配方（用 -o 排除生产资源等先决项）。默认、命令行 VERSION=dev / v0.4.1、可复现模式、Live+ext4 资源核对、关闭语言、另设 BUILD 共七组，选择与配方分词一致。原 root-stage 生产配方 2,263 B 完全不变。仅比较构建计划，不声称本轮编译、生成或启动。文档围栏、链接、路线图复选框数量和 `git diff --check` 通过。

初稿版本长度表达式的井号被 Make 当成注释，出现 `Unterminated quoted string`，改用 define。早期不稳定的 `sh -x` 管道跟踪行交错出现 `+ + grep`、`printfgrep`，导致记录器断言失败，实际退出码均符合预期；改用受限工具目录和 Make 单目标跟踪。旧原型允许命令行赋值，GNU Make 先剥掉了等号后的空格和制表符，三个应拒样例误收。正式入口仅接受两个原始环境值，已复验。摘要与结论见 [核对记录](root-stage-check.tsv)。
