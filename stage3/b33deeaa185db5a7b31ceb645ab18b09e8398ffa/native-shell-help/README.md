# mrdsh 通用内建清单：宿主与静态构建

2026-12-28（UTC+8）。主仓提交为所在目录的完整 SHA，基线 `f9723ef08c197968d6e00e4a79dc5244287d878d`，候选源码树 `6240bdde28572143b59b261672cf060f5b6d8420`。

本批只覆盖**用户程序前端**，不是普通账户登录或 Shell 来宾验收。没有启动目标 ELF、QEMU 或真机，无截图；没有认证会话、真实 PTY、文件写入、服务交流或持久性测试。没有改变旧维护 TTY、启动流程、授权或阶段勾选。

## 复现

x86-64 Linux 容器，GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1（宿主、x86_64-unknown-none、x86_64-unknown-uefi）、GNU Make 4.4.1、NASM 2.16.03。主仓 Makefile 校验固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 项 SHA-256。两树独立，分别从干净构建目录执行，版本均为 `VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`。Q 指本批测试文件绝对目录，O 指仓外空输出目录。

```sh
# 基线源码根目录
bash "$Q/build.sh" "$O/base"
bash "$Q/profiles.sh" "$O/base"
# 本提交源码根目录
bash "$Q/build.sh" "$O/new"
bash "$Q/profiles.sh" "$O/new"
cmp "$O/base/other.sha256" "$O/new/other.sha256"
diff -u "$O/base/sizes" "$O/new/sizes"  # 预期只差下面这一档
python3 "$Q/compare.py" "$O/base" "$O/new"
bash "$Q/host.sh"
bash "$Q/pins.sh" "$O/base" "$O/new"
```

## 结果与边界

- 两树 `make all check iso usb sdk-dist` 与明确列出的原生目标均成功。各 5 个 C 测试正常退出，`Ran 23 tests ... OK`。维护 EFI、Legacy BIOS、Live EFI、ISO、USB、受控测试盘、另外六个原生程序及 SDK 共 29 项分件 SHA-256 相同；清单哈希 `51776dbf1b09a3de4437bc5431d79f64ed2136b7e980768f6cb43f2d9be7ac29`。真实启动路径未改变；check 里的 QEMU Python 单测不启动模拟器。
- 真实 C 前端入口、共享 Rust 解析器及 SDK，调用边界为内存流。标准流、前台程序、HOME 输出、IPC 四档各与 hostname/uptime 开关交叉，宿主 GCC -O2 + UBSan（出错即停）和 Clang -Oz 共 32 档、1,488 例（含跨档重复）。逐字比对标准输出、诊断、结果码与历史。交互输入 `echo ok`、`help`、`history`、`exit` 依次得到 `ok`、`help  echo  history  exit`、`1  echo ok`，提示符另在错误流。固定 26 B 含 LF，不承诺任何可选命令、硬件或许可。
- 覆盖标准流无附加查询能力、分片长度 1–27、LF、CRLF、EOF、大小写、空参数、展开、引用、转义、重定向、简繁中和英文语法诊断、短写后中断、无进展及不合规写回复。HOME 输出与 IPC 两个构建另以只存在内存中的控制方向确认 `help > h` 和 `help >> h` 被拒绝，未发文件操作。独立完整适配器依旧向其自有映像回调查询同名程序，测试回调拒绝，状态为 127；没有实际启动。独立的 `native-shell/shell.o` 也随流式入口更新。
- 两树共各 16 个 Shell ELF，候选每件均检查模式 0444、1–64 KiB、三个 R/RX/RW 段、RW 仅零初始化且不超过 5 页、选档诊断和清单常量。仅 `native-mrdsh-command-hostname-uptime/mrdsh` 从 16 KiB 变为 20 KiB：RX 为 12,317 B，比三个 4 KiB 页多 29 B。其他 15 件字节数不变。补充比较 8 种只调整 help 分支位置和条件顺序的临时编译（分别在该组合及普通 HOME 输出档构建）；前者始终 20 KiB，后者始终 16 KiB。没有针对编译器排布改动其他命令或放宽容量限制。
- `git diff --check` 和变更文档链接到 `src/user/shell/README.md#独立程序` 的标题及显示字符串均核对通过。

关键日志：

```text
gcc/stream/plain: 46 cases, list=26 B, no extra queries or file operations: OK
clang/ipc/both: 47 cases, list=26 B, no extra queries or file operations: OK
29 identical non-Shell artifacts, 16 different mrdsh profiles, 1 updated component: OK
```

三档单独构建的未封装模板及严格打包工具，在基线和候选共 32 份 Shell 摘要中均只含当前选中的一份；每档模板 .mrdroot 逻辑 256 B、原始 512 B 且全零。第三档为上面的跨页组合，单独追加执行，命令已合入 pins.sh。该二进制需随实际发布流程重新核对摘要；本批未生成获准部署介质。

```text
build/native-mrdsh/mrdsh current shell digest 1/32 in both template and tool, empty template slot, size 635392 e3e70814b9f1bcf913f456ccc87e32cbf009ff4dad1468590c92f36448457657
build/native-mrdsh-ipc-hostname-uptime/mrdsh current shell digest 1/32 in both template and tool, empty template slot, size 663040 bddeb7039e0498400dca6d8113755ab4af7b3005c8f26f72c1f193e4b0012b2d
build/native-mrdsh-command-hostname-uptime/mrdsh current shell digest 1/32 in both template and tool, empty template slot, size 656384 9406277169b297377849dda830533cd314418fbd541a2e7b81fb12f2b18aad1a
```

测试与构建日志 SHA-256（完整日志不入库）：

```text
b0b87a5f3daf23e75dfdb1eaed4d03abc611c5117c3db5bf6431bfed87efaecd  base-profiles.log
b163f9de39afaea345c92501b2013a221ef4f651a9c4c2e30c999e59098efd00  base.log
7d08c6a57536152b2453f5f6fae6e12adf7d8e56473422f76b244a9b207883d8  compare.log
4bb5d27f0882ecd0109710ec463f86b9ad7b40c9af530ce2a5fbd942b0404f3f  docs.log
5a2bdbd957da5dd7539106f3bd3227105bdb18d0307e86970601afd744dbc282  host.log
da26475d4b2e41755cf35e21bc52ac6ca8d564352ea0949bea362e5a32c70c8d  layout.log
05b736773e50ffa1a2059853f3363dcbb488136c32801938fadeb873e41f7c04  new-profiles.log
77e60a57869d6389c03e1bd40abe1cfca43d8d41d75ed72dd9b5abaac8993ac8  new.log
1d54b5d7057ef9ce109c8a8bcbb41663d233fc4a98f670da86ef53f7c1d94fec  pins.log
c73c8bb3665ab99d5fa6fb91b820bbc5a9846eb0141aeae651c96cbb81485eb1  third.log
```
