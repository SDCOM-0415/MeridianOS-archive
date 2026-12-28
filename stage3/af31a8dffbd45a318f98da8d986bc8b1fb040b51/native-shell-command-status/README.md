# 3A-4 原生 Shell：上一条命令状态（仅宿主）

2026-12-28。主仓提交：`af31a8dffbd45a318f98da8d986bc8b1fb040b51`，候选树 `91f80e978b8bf4b304dc3d7cf0f5652503e2b6a4`，对照 `00aaaacf2a0e10c4f6db50c543ffc186df226859`。Linux x86-64 隔离容器，GCC 14.2.0 + UBSan、Clang/LLD 19.1.7、Rust 1.85.1（x86_64-unknown-none core）。无 QEMU、固件、磁盘、部署或登录；没有截图。只调用宿主链接的 C 入口与实际 Rust 解析对象，系统调用由合成同步回调提供，未执行目标 ELF。

## 复验

对照和候选分别放在相邻的 `baseline`、`src` 干净目录，测试夹具放其父目录，沿用 Rust 裸目标 sysroot。分别从源码根目录运行：

```sh
make -j2 native-shell native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc sdk-lines
make -C build/sdk-lines tail
bash ../variants.sh
# 在 baseline 中
bash ../run-host.sh baseline gcc stream none
# 在 src 中
python3 ../check.py
for cc in gcc clang; do for flavor in stream command output ipc; do
  for query in none host time both; do bash ../run-host.sh candidate "$cc" "$flavor" "$query"; done
done; done
```

- 基线 3 项：`echo $?` 报 syntax error，状态 2；原有裸 `exit` 已能保留完整子进程退出码。候选 32 档共 **12,464 次执行**，同一场景跨档重复，不是不同场景数。每档直接入口 63、完整回调 315、SDK 示例 7，具备前台程序的 24 档各加 6；均通过。首轮两档试跑未重复计入。
- 复核初值、非零及完整 u32（20 边界、128 确定性取样）、故障/终止 125/130、语法/文件错误 2/1、查找/启动/等待 127/126/125、关闭或提交失败影响、挂起重试不提前读下一行或重复启动，`exit $?` 不截断。覆盖单/双引号、转义、`$$`、赋值、环境满 64 项、展开长度边界、重定向目标不展开、空行/整行注释/历史与无回显、草稿字面文本。未实现行内注释或 `${?}`。
- 16 档静态 ELF 均为 0444、20,480 B，R/RX/RW 三段；R 和 RW 大小不变。普通版 RX 12,477→12,484 B；最大组合 RX 16,333→15,844 B。SDK `arguments.o`、`lines-tail.o` 与对照逐字节相同。从暂存树干净重建，16 个 ELF、shell.o 和两个 SDK 对象逐字节复现。复核文档本地链接和 Git 空白。此项不证明真实进程退出、寄存器门、终端、文件服务或持久历史验收。
- 前置失败：初次未指定裸目标 sysroot，Rust 报 E0463；指定已有目标 core 后通过。宿主夹具初版 GCC 报 env 可能未初始化，初始化临时表后重编，未放宽告警。中间词法候选的最大组合曾占 24,576 B；共用请求构造后恢复 20,480 B。初版额外检查假设所有 RX 都不增大，普通版实际多 7 B，已明确记录并核实各档页面数未增，没有放宽链接或装载限制。
- 关键输出：`candidate gcc stream none: PASS entry=63 callback=315 sdk=7 fixed=0 total=385`；`candidate clang ipc both: PASS entry=63 callback=315 sdk=7 fixed=6 total=391`。

## 本地完整日志 SHA-256

```text
1b14cafdb307ca256fec2f2ffb3a8cc693e6cb933bcedc3356baa39169882454  baseline-build.log
ccb3f65dd03eae9398b9115e897161a1ee8815cacf005de858285fdd55c96fe1  baseline-host.log
410bf5866a91123d77f4456504f60a026e787c5b647ddf2b992adebcd5b0f780  baseline-no-sysroot.log
ad6401612cd250e336a51b12052225f9e0c5b935e2363c89ddaa36816ff90895  baseline-uninit-fixture.log
e02e7ab2a9bed62424ec00a6b9b7693aa33b99d95c4dd3104cb81419a42f83b2  baseline-variants.log
19140c1652140ac3cbd0416a39428589e23bb999897aac7568fa40a3d30150ea  candidate-build.log
5ecc9bcc055954b699dbe6c3ff32e72235c31256fd410cf5a546d976491c5f53  clean-rebuild.log
b321ea03d2b4c04675da8bfb5859adbbfa05559877300187cc9ab7cd0b5422b5  inspection.log
a1987c3a4a67157e4740f7bf71d7dd4ff4311ab2e7748c75ba2005f1ff03fa67  matrix.log
5bf52822e244358f1898eb38d8ae3f2da5e6f97bb7b158ea085505b32000f260  smoke-host.log
78214de845a3d900b57340910275b488f9c6350e75ac56f0ed39688092af6bc9  src-variants.log
2bf5879749b6ef9bded084609161eee6f5315fc953cb5e92892e5e24ebbc0ac2  static-v1.log
c818d0fc41735cb51dd15bdd32f29359409da714cfa5c10865eab450d09d57ff  static.log
e8a5dfd54f1af9bccbe30219100b2a2bc06d06d9f21a417c6dd80c1d9b44495c  v1-build.log
0e2ddb62a6483d4f4a0bbafed354f1dc8691448a1cc5b27b6b5679264e24fd8e  v2-build.log
ed27e91fd623c3d0a743d430d0ec97cd07db89a111598bade8f522205ecba178  v2-variants.log
```

## 独立复验

根代理用独立检出应用补丁，确认 Git 树与主仓提交一致。重跑了 16 档基线及候选 ELF 链接（两边均 20,480 B），核对 SDK 两件对象逐字节一致。宿主 GCC 标准流 385 次、GCC 输出+双查询 391 次、Clang IPC+双查询 391 次均通过。比对脚本第一次使用错误的 SDK 产物路径、首次 Clang 复验未加载工具链路径，纠正后通过。

```text
bf952754c6b42756a5c73bb2231aac426be96b7936f20a12177787ad8365d553  独立基线构建
288fc8354bd4e64eb9242f3c631a4ba6f9444bdec9f66ca2f04c259a13811c8a  独立候选构建
041569c0d61fd54e207ae67a97b51d547f1b366f89cd8cdcb57ff68d4eb3fd7b  独立 Clang 宿主复验
```

这批不勾选路线图条目，仍未验证来宾登录、真实持久文件或重启。
