# mrdsh 交互式逐行草稿：宿主与静态构建

2026-12-28（UTC+8）。主仓提交为上级目录的完整 SHA；基线 `af1209dfeb204e9812fccb5f91cbe6538757dc1e`，本次测试源码树 `34fab9bc6d680e230754ed4701390faa176a602d`。仅覆盖用户态前端的**易失草稿**。不执行目标 ELF，不涉及启动路径，未运行 QEMU 或真机，无截图。没有真实登录、PTY 设备、授权程序、文件或 HOME 写入、跨重启验证，不能代替 3A-4 验收。

## 复现

x86-64 Linux 容器；GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1（宿主、x86_64-unknown-none、x86_64-unknown-uefi）、GNU Make 4.4.1、NASM 2.16.03。Makefile 校验固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。构建参数 `-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`。

`B` 和 `N` 为分别干净的基线和候选源码根，`Q` 为本目录，`O` 为空目录，均用绝对路径。沿用[此前的 help 验证](https://github.com/SDCOM-0415/MeridianOS-archive/tree/16b0271e953b369ccef12434dd1fa967aa6df0b2/stage3/b33deeaa185db5a7b31ceb645ab18b09e8398ffa/native-shell-help)的构建及回归脚本；取固定提交 raw 文件，逐个校验后使用，不改旧证据。

```sh
set -eu
H="$O/helpers"
mkdir "$H" "$O/help-ret"
P=https://raw.githubusercontent.com/SDCOM-0415/MeridianOS-archive/16b0271e953b369ccef12434dd1fa967aa6df0b2/stage3/b33deeaa185db5a7b31ceb645ab18b09e8398ffa/native-shell-help
while read -r hash name; do
    curl -fsSL "$P/$name" -o "$H/$name"
    printf '%s  %s\n' "$hash" "$H/$name" | sha256sum -c -
done < "$Q/helpers.sha256"
cd "$B"
bash "$H/build.sh" "$O/base"
bash "$H/profiles.sh" "$O/base"
cd "$N"
bash "$H/build.sh" "$O/new"
bash "$H/profiles.sh" "$O/new"
cmp "$O/base/other.sha256" "$O/new/other.sha256"
python3 "$H/compare.py" "$O/base" "$O/new"
python3 "$Q/size.py" "$B" "$O/base/profiles.sha256" "$N" "$O/new/profiles.sha256"
bash "$Q/run.sh"
bash "$Q/instances.sh"
python3 "$Q/help-expected.py" "$H" "$O/help-ret"
bash "$O/help-ret/host.sh"
bash "$H/pins.sh" "$O/base" "$O/new"
```

## 结果

- 两树分别构建 `all check iso usb sdk-dist` 和脚本所列的原生目标；各 5 个 C 测试正常退出，Python 各 23 例 OK。29 件非 Shell 产物（含维护 EFI、BIOS、Live、ISO、USB、测试盘、其他程序与 SDK）逐字节一致；独立组件和 16 档用户态 mrdsh 摘要变化。
- 真实 C 入口、Rust 解析器与 SDK，以内存隔离输入、输出和错误。GCC -O2 + UBSan（遇错终止）和 Clang -Oz，各按标准流、前台程序、HOME 输出、IPC 四档与 hostname/uptime 关、单开、双开交叉编译。32 组各 58 例，共 1,856 例通过；只接受 INFO、PID、READ、WRITE 调用，输出档只提供不通信的测试句柄。
- 覆盖显式 `-i`、字面入口、拒绝路径/重定向/引号/变量入口、脚本下一行不误吞，空行、冒号转义、整行插替删、末行删除、预览、编号、清空、退出、取消。16×127 字节、全部插删位置、128 至 4098 选定超长输入、控制字节、无效与溢出行号；草稿不进历史、不执行文本或改写变量；正文 12 档短写，错误流单字节短写。输出中断后保留草稿，不重放已写前缀；零写、超量、异常载荷、提示或读取失败；中英文 EOF 诊断，未换行的 `:out` 不输出。
- 另以两编译器各测两个流式实例逐字节交错，半条替换指令、已收 `:out` 未收 LF 时各中断一次，读预算为 0 不耗输入；恢复后只输出各自文本，退出和 EOF 清空会话。完整适配器对 `edit` 仍查一次外部映像，未授予句柄，返回 127。旧 help 回归仅更新交互提示清单这一条预期；非交互清单仍为 26 字节，32 组共 1,488 例回归通过。
- 16 档 ELF 均为 0444，R/RX/RW 三段；8 档从 16 增到 20 KiB，另 8 档仍为 20 KiB。RX 12,477–16,333 字节；RW 零文件字节，各档内存尺寸不变（18,624/18,632/18,648/18,672），未给每个实例增页。草稿 2,049 字节复用原解析区。三档未封装模板和配套打包工具各只命中对应 Shell 版本（32 选 1），模板的 .mrdroot 逻辑 256 字节、原始 512 字节且全零。未部署、未授予执行权。
- `git diff --cached --check`、两处新链接与目标标题及 Markdown 围栏检查通过。

**一次对照失败及重测**：早期试编 `native-shell native-mrdsh native-mrdsh-ipc` 复用了基线构建目录。事后复查基线文件，首个摘要断言失败，`sha256sum -c` 定位到标准流和 IPC 两件已被覆盖。弃用混合目录；在独立干净基线重新构建这三个目标、另加 `native-mrdsh-command native-mrdsh-output`，再跑 `profiles.sh`。16 件 ELF 和组件与试编前的原始清单全部一致；候选另行构建。上面的大小对照仅用通过摘要复核的文件。

关键输出：

```text
gcc/stream/plain: 58 memory-stream cases; session=18624, scratch=8192, draft=2049 OK
clang/ipc/both: 58 memory-stream cases; session=18672, scratch=8192, draft=2049 OK
gcc: 2 interleaved streams + 2 resumed reads + 1 custom-adapter lookup OK
clang: 2 interleaved streams + 2 resumed reads + 1 custom-adapter lookup OK
gcc/stream/plain: 46 cases, list=26 B, no extra queries or file operations: OK
clang/ipc/both: 47 cases, list=26 B, no extra queries or file operations: OK
29 identical non-Shell artifacts, 16 different mrdsh profiles, 1 updated component: OK
grew 4 KiB: 8 unchanged file size: 8
build/native-mrdsh/mrdsh current shell digest 1/32 in both template and tool, empty template slot, size 635392 d3785ea386e069d0f536fe6b1366e03b2cf00c436bcbd8c15e50a107d805ccfa
build/native-mrdsh-ipc-hostname-uptime/mrdsh current shell digest 1/32 in both template and tool, empty template slot, size 663040 6fb1a91b41a0971f635d5c941df22a206434df3a7374901017556237cab75df6
build/native-mrdsh-command-hostname-uptime/mrdsh current shell digest 1/32 in both template and tool, empty template slot, size 656384 c7d6027487e4eef13d6d3c5dd9a7ab50a4623bae6ca18144fe4762a18e376d4c
```

完整日志和清单的 SHA-256（不附原文件；reused-output 为上述失败）：

```text
05a5b5efbcadf4719f42411b8b40d83471c785ef575c1afddb7a5fda7229d6a6  logs/base-profiles.log
35adba94e6477fc5105f90926a0bc026fa4672af2a0dc6073d42f81ca6753fbb  logs/base.log
88dfe2450b43a6ddb4a17ff3a7ac9f4aa473388f92a6703882dfdec7b41b3d55  logs/compare.log
64e96708926181a40c156fe378ca12875180c1278be1e08ef09c029fbc87cbfc  logs/docs.log
10ae249d6b2f495052c2869e0c9b8d193b147d5b89b7855d98ce5925e93aefe6  logs/first-build.log
5a2bdbd957da5dd7539106f3bd3227105bdb18d0307e86970601afd744dbc282  logs/help-ret.log
33bc7a6b4d211d977f3996e2de381f9f09eb72895f6a96b343ee4db6bf26a7bf  logs/helper-hashes.log
476bb4272920278caa9d6a5ae66626c3d9183f5f93193484f040d67ca9318cc2  logs/helper-help.log
d8a14882b70c493d6e43a54c555aab80190e13f3427eb4c6f5505e6e347a1275  logs/host-initial.log
e8b2029fa22d5117c544086789a92c313d2921ed2d9441a0cdcddefe37ddb10b  logs/instances.log
a6e8e2fef0fff302661ca008ac264374739d9b57c6689668c11667fd79467ee4  logs/new-profiles.log
a50e17e693a58fdc1d2461d48623c591aa1bf7c4b2ade3f938adde4a37b11460  logs/new.log
2766d9b3b21edce3794a201aadd352ee46817ec34ef5fda9eb58c7c86121897f  logs/pins.log
f39d78d8f8050a1ef485834b681d588ad28fbaf826f55169fb779d97d5132873  logs/rebuild.log
56cbddac52ea67a6ff34834fb9938a5f705436319d7b8264d945a7cd29c5c261  logs/reused-output.log
3722679dce9ffed2955a3a91af14679c84d4ff340ade9b12b1553d1edd60ca34  logs/size.log
51776dbf1b09a3de4437bc5431d79f64ed2136b7e980768f6cb43f2d9be7ac29  out/base/other.sha256
51776dbf1b09a3de4437bc5431d79f64ed2136b7e980768f6cb43f2d9be7ac29  out/new/other.sha256
f50e7acfff36a8bbf1b20cbff235a4bc9e5e47f620e3464498136d8360ec6ca7  out/base/profiles.sha256
ebd926a3d97c785e3e0f1b9951ad82cc660893ec908ab02b099d7d7d2fa9eaa4  out/new/profiles.sha256
```
