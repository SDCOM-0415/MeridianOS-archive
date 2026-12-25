# SDK lines：CLI 参数规划与行尾转换

2026-12-25 05:12–05:18 UTC。主仓 2ad623b304160f6d2959d64eb7e7f8174da32990。本轮独立验证基线 91d2d0aa48b425426f7a978119df0b9b92e01ce2，候选树 e0665e5352b8fd6095ec3b2d8b9ae38a9591bc23。x86-64 Linux 6.18.64 容器；Clang/LLD 19.1.7、Rust 1.85.1（含 x86_64-unknown-none core）、GCC/G++ 14.2、GNU ar 2.44。nice 19 单任务，LLD --threads=1。

## 验证范围

- 父与候选分别运行 `make -j1 BUILD=d RUSTC=/unavailable/rustc sdk-dist sdk-lines sdk-sysroot`。复制到中文带空格目录，在模板副本用裸目标 rustc 执行 `make -j1 all library`，候选另执行 `make -j1 tail`。原字节库、scope、arena、sdk-dist、sysroot 库、默认模板对象和四成员模板归档逐字不变。候选用无 Git 元数据源树检验。
- 按 SYSROOT.md 用 clang.rsp、cxx.rsp、rustc.rsp 和 `ld.lld -m elf_x86_64 -r -static -T component.ld` 独立编译六个对象、链接三个库，结果与 `make tail` 逐字一致（lines-tail.o SHA256 af48cfa33478b47c3b0165de4769cb9f4c789e2f68d55def1cb5891320c9e1d8）。`readelf -Wh` / `nm -u`：两条路径和再合入 README 调用者后均为 ELF64 REL，入口、程序头及未解析符号为零。规划对象单独只引用 meridian_memset_v1、meridian_start_env_v1、meridian_start_pack_v1。3 篇文档围栏、42 个本地路径以及两处新锚点通过。
- 宿主只运行合成输入的本地 PIE（DYN）。`rustc --edition=2021 --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=2` 编译 arguments.rs、fold.rs。`gcc -std=c17` / `g++ -std=c++17` 配合 `-O1 -fPIE -pie -g -Wall -Wextra -Werror` 编译模板和独立逐字节对照，分别链接复制的 SDK 归档、或直接编译 SDK C/C++ 源。后者 C/C++ 加 `-fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer`，ASAN_OPTIONS=detect_leaks=0:halt_on_error=1，UBSAN_OPTIONS=halt_on_error=1；Rust 未加 sanitizer。下列为每轮数字，不累加。
- `MODEL cases=77706 ok=57953 rejected=19753 argc_checks=81333 env_checks=80307`。覆盖 256×256 两字节尾部、单/双引号拼接、转义、两种变量引用和空值、按名称排序、逐字节变量内容及路径字符、缺引号、缺分隔符、重复目标、额外词、控制字节、超长、64 参数与 64 变量同时恰占 4096 字节及超限。另做 10 组空指针、SIZE_MAX、长度、工作区和输出区检查。展开值内的运算符、美元符和控制字节不会二次解释。
- `LINES calls=3818 ok=2302 failed_untouched=1516 targets_checked=8082`。实调 example_lines_tail_v1 → example_lines_input_v1，覆盖显式空参数覆盖默认值、零参数选 LINES_TEXT、CRLF 和独立 CR 转 LF、缺少正文、多参、非法语法和目标过短。失败无目标且正文缓冲区和边界哨兵不变；转换后工作区全零。README 的 C 示例单独宿主运行：`3c 41 0a 42 3e append=[13,25)`。
- 负例：用不含 start_pack.o 的独立归档夹具，原默认组件和模板归档一致；可选目标按预期因 `U meridian_start_pack_v1` 拒绝并删除残缺对象，恢复正常归档后重建逐字一致。首轮依赖检查失败：夹具先 `make -B tail` 强制重建共用对象，默认产物因此已过期；此时不加 `-W` 也会重链。仅修正夹具，先将默认产物重建到无待办，再测 6 个 `make -n -W` 依赖路径；扩展专属文件不影响默认目标。产品未改。
- 本例只处理已选工具的参数部分。`>`、`>>` 只记录目标模式及原行的路径字节范围，不读写文件、不派发命令、不查宿主环境。不触及维护 TTY、引导或系统 ABI。无客机、屏幕、加速或截图，未执行裸目标程序，未验证登录、进程、持久化或用户态 Shell。

## 原始日志 SHA-256

- bare-0（通过；草稿裸链接，产物与最终候选一致）：6b010af26625b6ad8e8c2d8ecf77617f0aa8aa5502d995de527152bd986adb0d
- native-0（通过；前测 76,934 组）：e66195607c198a6f01b81c6460049c5b4c4ae9e2a3b535f6dec44ed928bbaa47
- sanitize-0（通过；前测 76,934 组）：76675f8e20a8119c2d8490b313ed2e16111ff239776321da975fb9c3b4da4d00
- build-1（通过；候选与基线构建、旧产物逐字对照）：5da7fcfa92e048b1bb0ad74fd5411b0cb4f2ed8da8735b8b361bb49300fcc11c
- native-1（通过；冻结候选宿主对照）：94b42655a2f5eaf33aed91f98f75fbe1a869b2b26a197dc629492f1cd7757162
- sanitize-1（通过；冻结候选 C/C++ ASan+UBSan）：1f183b96d6e90016648007fb9d0bcf58c0690445b7f775c54815d2a5deadf175
- docs-1（通过；独立 sysroot、示例与文档）：fb9235ca8bb2f4d4efe66ca76a2b2c4dfe4c3453b5983148c10632e688e5c5ef
- negative-1（失败；依赖测试夹具未先同步默认产物）：dbaf4fdc59b158ba9b393a6b9a5f00b2b590c8ce5341067fddb74af22bf6701f
- negative-2（通过；预期拒绝、恢复、依赖复查）：eee52b836a7273aaa6c3d7cc6edbc7faffa45e09e2841b81165915884728ee97

## 已推主仓整合树复验

主仓 `2ad623b304160f6d2959d64eb7e7f8174da32990`，树 `afc2532c0c864d01879996cadaf9e3203796037a`。最后整合复测从新输出路径运行 `make -j1 BUILD=<temp> RUSTC=/unavailable/rustc sdk-lines sdk-sysroot`，用固定裸目标 Rust 和单线程 LLD 在生成模板运行 `make -j1 all library tail`，再以真实转换器及同一合成语料运行 GCC/G++ 宿主 PIE。三份裸目标产物摘要与独立候选相同。关键段：

```text
ld.lld --threads=1 -m elf_x86_64 -r -static -T "share/meridian/targets/x86_64/component.ld" out/lines.o out/input.o out/lifetime.o out/fold.o lib/libmeridian_scope_v1.a lib/libmeridian_arena_v1.a lib/libmeridian_bytes_v1.a -o out/normalize.o
ld.lld --threads=1 -m elf_x86_64 -r -static -T "share/meridian/targets/x86_64/component.ld" out/lines.o out/input.o out/lifetime.o out/fold.o out/tail.o out/arguments.o lib/libmeridian_scope_v1.a lib/libmeridian_arena_v1.a lib/libmeridian_bytes_v1.a -o out/lines-tail.o
af48cfa33478b47c3b0165de4769cb9f4c789e2f68d55def1cb5891320c9e1d8  out/lines-tail.o
a31ba58b5a58c2bdbaf0ed1f6d0e2ce85d86fc1bc9b266f8629e277928ce77d9  out/normalize.o
786d05e5840fec26953e00302853d91a282d0c79ff88812a5dfd33e999efb48a  out/libexample_lines_v1.a
MODEL cases=77706 ok=57953 rejected=19753 argc_checks=81333 env_checks=80307
LINES calls=3818 ok=2302 failed_untouched=1516 targets_checked=8082
d21fb338a28c394b93e4cd5a75fa7d9f2dc0e0301eda6525156dec691bf9fcbf  host.log
```
