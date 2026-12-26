# 3A-4 原生 Shell 前台循环：宿主合约与裸目标组件

- 主仓提交：`4fb421e07e618a48eee8701b135102cb724e879c`；候选基线 `747c36b4f16c977ae4e29727275c12676ab3a3f3`，实测候选树 `727ff4e69ae4d41aa88ed5038a877c7078c46f66`。
- 2026-12-26 11:50–12:04 UTC；Linux x86-64 隔离容器，GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1，Rust 裸目标 `x86_64-unknown-none`，C 目标 `x86_64-unknown-none-elf`。不使用 KVM、TCG、固件、系统镜像或物理盘。
- **仅宿主和交叉构建通过。** 执行的是产品 Shell 循环、Rust 解析器、SDK 和 ABI 编解码器。宿主夹具只提供输入、回调返回和内存中的输出事务，用于逐项核对请求、调用顺序、所有权、错误和回滚。没有来宾用户进程、真实文件服务、PTY、授权或跨重启写入；不作 3A 路线图验收。无来宾画面，未生成截图或打包构建产物。

## 结果

| 目标 | 结论 |
| --- | --- |
| `make native-shell`、SDK 分发、sysroot 和模板 all/library/tail | 独立 `shell.o` 为 x86-64 REL，未定义符号为空，text 11,414 B、data/bss 均 0。布局预览 15,101 B，两个 PT_LOAD 为 R 与 RX；仅选函数地址检查高地址重定位，不是进程入口，未执行该预览。 |
| GCC ASan/UBSan、Clang -Oz、Clang 链裸目标组件以及该组件与 ABI 编解码器联测 | 每组 55,654 个会话、55,864 条非空命令、53,107 次暂停返回；每组 55,488 种组合核对授权/打开/创建/关闭/收取/提交、异常原因和退出码。C 源码仪器化不覆盖预编译 Rust 对象。 |
| ABI 联测 | 解码 918,984 条请求，按真实格式装配并逐字节核对 32,445 个子启动块（含创建失败路径上的请求，不是已启动进程数）。 |
| SDK 旧模板差分 | 与 `07fd511ad4407e57f64e889e2d41a17a5573f3a2` 的 `example_args_v1` 比较 32,872 个结果和整个工作区，完全相同：823 成功、2 顶层无效、29,935 语法、40 限额、2,072 环境错误。 |

重点断言：缺任一适配器或缺 INFO 0–8 任一能力均拒绝，绝不回退维护 TTY；无输出授权不启动，目标不改投其他目录；创建失败先撤回临时写者再关映像，成功先关父方映像再收取指定子进程。暂停后不会重新打开、重复创建或抢读下一条输入；关闭和提交错误不覆盖原始失败。核对单字节读取、4096 B 边界、超长行排空、EOF 前无换行命令、空行保留状态、正常 u32 全位宽与异常原因、64 项 argv/env、变量替换失败保留旧表、引用和展开不重新分词、回显开关与字面输出、相对/绝对路径覆盖与追加、短写及零进度回滚。

## 复验命令

在主仓根目录，`T` 为下列两个外置 C 夹具的所在目录；`W` 为独立临时目录。`RUSTC` 指向带对应裸目标 core 的编译器；此处用 `rustc --sysroot <已安装的目标 sysroot>`。模板差分需要上列基线对象在本地主仓中。

```sh
make -j3 native-shell sdk-lines sdk-sysroot sdk-dist
make -C build/sdk-lines -j2 all library tail
nm -u build/native-shell/shell.o
size build/native-shell/shell.o
ld.lld -m elf_x86_64 -static --orphan-handling=error --fatal-warnings \
  --defsym=MERIDIAN_LAYOUT_ENTRY=msh_run_v1 -T sdk/targets/x86_64/layout.ld \
  build/native-shell/shell.o -o "$W/shell.layout"
chmod a-x "$W/shell.layout"
readelf -W -h -l "$W/shell.layout"

common='-std=c17 -Wall -Wextra -Werror -Wpedantic -fno-pie -no-pie -Isdk/include -Isrc/user/shell'
src='src/user/shell/loop.c build/native-shell/parse.o sdk/src/bytes.c sdk/src/start_data.c sdk/src/start_pack.c sdk/src/decimal.c'
gcc $common -O1 -g -fno-omit-frame-pointer -fsanitize=address,undefined "$T/shell.c" $src -o "$W/gcc"
ASAN_OPTIONS=detect_leaks=0:halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1 "$W/gcc"
clang $common -Oz "$T/shell.c" $src -o "$W/clang" && "$W/clang"
clang $common -O2 "$T/shell.c" build/native-shell/shell.o -o "$W/rel" && "$W/rel"
$RUSTC @sdk/targets/x86_64/rustc.rsp src/kernel/native_abi.rs -o "$W/codec.o"
clang $common -O2 -DWITH_CODEC -Iinclude "$T/shell.c" build/native-shell/shell.o "$W/codec.o" -o "$W/codec"
"$W/codec"

git show 07fd511ad4407e57f64e889e2d41a17a5573f3a2:sdk/examples/lines/arguments.rs > build/sdk-lines/baseline.rs
$RUSTC @sdk/targets/x86_64/rustc.rsp build/sdk-lines/baseline.rs -o "$W/base.o"
objcopy --redefine-sym example_args_v1=baseline_args_v1 "$W/base.o" "$W/reference.o"
gcc $common -O2 -Ibuild/sdk-lines -Ibuild/sdk-lines/include "$T/compare.c" \
  "$W/reference.o" build/sdk-lines/out/arguments.o build/sdk/lib/libmeridian_bytes_v1.a -o "$W/compare"
"$W/compare"
clang --analyze -Xanalyzer -analyzer-output=text -std=c17 -ffreestanding -fno-builtin -Isdk/include src/user/shell/loop.c
clang++ @sdk/targets/x86_64/clang.rsp @sdk/targets/x86_64/cxx.rsp -Isdk/include -x c++ -fsyntax-only src/user/shell/shell.h
```

## 失败和复验

- 初次交叉编译未配置独立裸目标 core：`error[E0463]: can't find crate for core`。选择已安装的 1.85.1 裸目标 sysroot 后重新构建成功，未用 Linux/UEFI Rust 目标替代。
- 早期对象检查发现 7 条低位 `R_X86_64_32` 字符串地址重定位，改用 `-fpie -mno-red-zone`，高地址离线布局通过。
- Clang 静态分析先后发出 1、2 条参数/环境字段可能未初始化诊断。补充首参数计数与边界检查，取一次不可变环境计数供读取、赋值和启动共用；未屏蔽警告，复跑无诊断。第二次日志中 grep 试图读写同一日志失败，未据此判断通过；最后一次用独立诊断文件核对。所有最终矩阵在最新基线独立重建后重跑。

```text
codec: 918984 native requests decoded; 32445 child startup blocks packed and compared
PASS: 55654 sessions 55864 completions 53107 pause returns 55488 matrix rows; host-only
PASS: 32872 byte-identical template results/workspaces [823 ok, 2 invalid, 29935 syntax, 40 limit, 2072 env]
clang static analyzer: no diagnostics
ALL_HOST_CASES_PASS
```

## SHA-256

仅保留全量日志摘要和上述结论。01 工具链失败；02–10 分项构建、差分或矩阵通过；11–12 静态分析有告警；13 修正后无告警；14 最终基线、宿主矩阵、交叉链接及链接/路线图校验均通过。

```text
c23835e3c6b08fabfe2a41b4c66243378e5719a7c3fa6337ff7aa62f1b891697  shell.c
bf4a464cef0b9d28ceb47360282ffbdef7a5c188b9b621541fe2420707ed524c  compare.c
b6909be06cb6088d361cf41ccdb44989ca65b27fa811ae8471a982129cceb330  01-parser.txt
20741e7a0a0091a05f97f560bf37178d7b6d4ea5384ffffd8eee5c01d5c6a552  02-parser.txt
4f43577428fa62a60b469b893cfd3f1442c22b4bef9fff1930ffa88925b934ab  03-shell.txt
38f8844e89523504daca6ca89033b05836da99f80f30cffcf2e72c459603633d  04-combined.txt
45ec2585d69fc0760462ce7473a1b3e84a8efb9601aee61b52a9223c726939da  05-gcc.txt
e47b9ec35d2197c7f26453a8b68d3ec46619f55695e108e249720b97cf0f1df4  06-clang-and-rel.txt
02d735e4840243493aef9fdb39cc7e2b107e9bc8728d6c8c49a3847cc1f4ab12  07-parser-diff.txt
4b5342d67193a8c1ad55a77ec0fae374afbfebe31136b8b0fe859649d7573479  08-pie-and-abi.txt
bb54b99327f71cdb22b6ff22bbc5ad73ec11da42d23fd1fab179ac0f1ac9c0f8  09-final-sanitized.txt
624bb1d2180fe0c0789c30783d6f94162189c395f2f75cb0a2b2d0e58b0724b7  10-clean-final-abi.txt
a1227e584607151e9c2786b01fa04b845fff4d6c999d375ae1ee0f4cdf234ad6  11-audit.txt
6d33d1cc9f89e9fe4410d1a51aaffb61c664b3ca650f42202a45f8e9660d355b  12-analyze.txt
488b42be86623acf119c52f74390c06cad60ebff3cd100c29f14d30bf7e8da35  13-analyze.txt
0993ac1ce22b4509852994464141eacf58d4eff043fb68af892edd68f673fbfb  14-final-current.txt
```

## 主仓整合复验

精确主仓树 727ff4e69ae4d41aa88ed5038a877c7078c46f66。默认干净 all/check/iso/usb 通过，BIOS Live PE 1,019,392 B，ISO e9aea49eb0cb6918475334f00a2d4bf045ece670cd4f608d0af082bd2f20b580、USB 1eaec765b1ff1696baf9bcf3ffc20f76f8588044c12b9604082a05542e2609ab，与原生 ABI 批次相同。构建全量日志 SHA-256：dff75fbe56b4cf35a7b4198c9af2bbd5ea0cc75cd53ab8d5a0f7b014daf1df4b。
另在独立构建目录执行 native-shell sdk-lines sdk-sysroot，裸目标 ELF64 REL、nm -u 为空，工具链明确使用 SDK 的 x86_64-unknown-none sysroot。全量日志 SHA-256：74327d385d547391aa78166cdfadeec41eb08f10a345b50ab1b09471e9a287b4。未执行来宾或格式预览。
