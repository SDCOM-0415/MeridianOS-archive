# 固定 mrdsh 的 uptime：宿主回归与部署构建

2026-12-28（UTC+8）。主仓提交见本记录所在的完整 SHA 目录；测试基线 `70361a09e47a4226c831f7ea871d14eff1d14549`，候选源码树 `375edb2cdf0c9e89d487131f26f4441e812de2e4`。含基线的存储服务 READ 状态修复，未改动该服务。

**结论：通过下述宿主与静态检查，不是来宾验收。** 此批只改部署选项选中的用户程序、相应的构建选择和文档。无新 ABI、系统调用、时钟源或授权，不改变普通启动逻辑。未运行目标 ELF、QEMU、真机或实际账户；没有截图。未验证真实 PTY、进程调度、磁盘持久化、普通登录及跨重启。没有据此勾选路线图。

## 复现

x86-64 Linux 容器；GCC 14.2.0（-O2、UBSan，错误即停）、Clang/LLD 19.1.7、Rust 1.85.1（宿主和 x86_64-unknown-{none,uefi}）、GNU Make 4.4.1、NASM 2.16.03。由主仓 Makefile 核验已有固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 项 SHA-256。无虚拟机加速；check 输出的 QEMU 名称来自 Python 单测，不是实跑。

在基线和候选两个独立、干净检出根目录分别执行。Q 为本批测试文件的绝对目录，O 为仓外的空输出目录。两个构建共用 `VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328` 和 -j2。

```sh
# 基线
bash "$Q/defaults.sh" "$O/base.sha256"
bash "$Q/matrix.sh" "$O/base" old
# 候选
bash "$Q/defaults.sh" "$O/new.sha256"
cmp "$O/base.sha256" "$O/new.sha256"
bash "$Q/host.sh"
bash "$Q/check-profiles.sh"
bash "$Q/matrix.sh" "$O/new" new
```

- `defaults.sh`：两边 `make all check sdk-dist iso usb` 和独立原生目标均成功，5 个 C 测试程序正常退出、Python `Ran 23 tests ... OK`。EFI、Legacy BIOS、Live EFI、ISO、USB、受控测试盘、独立程序/组件及 SDK 共 34 件按相对路径逐字节相同，清单 SHA-256 `de0bdc1aa717eb6273bcab5110c7002c7193ac21b2e2489648cd32cdf9a77d15`。
- `host.c` / `leaf.rs`：实际 C 前台循环、程序前端、SDK、Rust 解析器；D-028 采用内存回调，不接硬件。4 种前端 × 主机名开关 × 单调时间开关 × 2 编译器，共 32 档、11,312 次输入流校验（包含跨档重复）；10,352 次采样请求。240 次走实际 `installed_monotonic.rs` 和 `clock.rs`，用受控计数器及独立 128 位计算核对未初始化、0、本次 PIT 分频整秒、长时和饱和。其余覆盖不足一秒、分/时/日进位、超过 32 位秒数、缺位、错误和畸形回包、英文及简繁中文、短写、零进度、语法、echo/历史不变。64 次走实际 MHO1 前端与内存应答，含覆盖/追加、拒绝、写入中止与提交失败；没有可用样本不暂存。示例日志：
  - `gcc stream hostname=0 uptime=1 checks=694 samples=641 clock_leaf=15 staged=0 OK`
  - `clang ipc hostname=1 uptime=1 checks=707 samples=653 clock_leaf=15 staged=8 OK`
- `matrix.sh` / `elf.py`：标准流、前台程序、HOME 输出、IPC 四档分别在同目录走关闭、只开 hostname、双开、只开 uptime、回切关闭。20 次候选和 8 次基线静态构建通过。各档 ELF 为 16 或 20 KiB、0444，R/RX/RW 三段、零初始化私有工作区；部署模板 `.mrdroot` 为 256 B 逻辑、512 B 原始、全零。对照 16 份不同的 Shell 摘要，每次模板和打包工具都只包含当前选择，回切后三项摘要还原。8 个老档的 ELF 和模板均与基线相同。6 项无效配置均按预期拒绝；文档变更 5 个相对链接及标题和 `git diff --check` 通过。

## 前置复核与限制

最初基线 `ec2cc2be516490e941bee31fadd8962382aec599`。跨目录对照时 8 项旧档宿主工具 `mrd-installed-programs` 的 SHA-256 不同，二进制含各自绝对源码路径；同路径分别干净重建后 8 档 ×（Shell、模板、工具）24 项全部相同。没有在本批修工具，也不声称工具跨目录可复现。前置 16 档摘要重查的外围比较命令曾误把变量当文件名而失败，修正比较路径后 16 份三项清单逐件一致。同步新基线后重新跑上列宿主、构建、选档和字节检查，未把跨目录宿主工具列作逐字节一致项。

全日志只留 SHA-256（下列文件名为各次构建与测试的记录标识）：

```text
339f0544c983ab2b459f11a262433a91a114940039ebc6a232cce24df9964f9d  latest-base.default.log
e4734b3b7722f3eb2cf8117cf3185492b2689c749e331697b832ac86f7110581  latest-base.matrix.log
24266ebf33bf7eb9af3dd078dd344145e2c3744c7b75b3953566dae3bd3beb53  latest-host.log
3fa676ccf15dca688edccf16b64c9e72884366a01bbe52d8a220cbad672909f3  latest-new.default.log
7a58d4670efdc9528e1353df21e7039860192609f65f30413e19b585a0bafa44  latest-new.matrix.log
89b18956b9fe433e08e64a2b0de216a823d6b548630ae8ce4afd6541134ff4f1  latest-profiles.log
e9ead401286487e9dc51a964bd81deede178293e3be43c8046cfcb35c0574ae1  base.default.log
417c460d101b6f91acf9414ef4af5c41fec43086769f44821f58b5f478a2999a  base.matrix.log
3b4191b3524afd8be331bb257b50a15e2e0111c4b3def9e65a2df604e66ff562  new.default.log
ff68ea2e26f69815e6d61822e03bef65abefc97f1af7e40fc37006254974e2f8  new.matrix.log
24266ebf33bf7eb9af3dd078dd344145e2c3744c7b75b3953566dae3bd3beb53  host-1.log
1d394880bed50a88f9efc153a44040804a3cee28360cfc42c2565e9bcd4ccda4  same.default.log
55dd2eb4dc2d4992f5ba744796d271152cd3d4a80f05fab32edeadf9fd555588  same.matrix.log
31f93dfc4f88992fcc6e4776aa0d954462b8ef895959922d5776d219ecb2f225  pins.log
```

发布前独立回归：全 32 档宿主和六个预期拒绝均与上列日志完全一致。另以同版 Rust x86_64-unknown-none sysroot 构建双开前端，复核只有所选 ELF 摘要被模板和工具引用，未封装模板为 636416 B。首次用非标准 BUILD 路径被可复现构建守卫拒绝，改用默认 build/；首次交叉编译未选目标 sysroot，Rust 报 E0463，补齐匹配 sysroot 后成功。两次初始环境失败分别记录，不作验收数据。

```text
1dcbd8c333a8b6b8230c91699523898c9569dca98e2af2dbba9ea592ab51bcac  .qa/build.log
95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502  .qa/build-flag-reject.log
1378b5fe2b6e6edba45ad97c7cda43b23dc9cf097514daaa9f957ee820bfeced  .qa/build-missing-target.log
47ae5793aab5a312b9ffe1597f473c330938d8ce5f5885cae935ce40f4be6822  build/native-mrdsh-hostname-uptime/mrdsh
2298d77d903209e5bf9ca1210cfce6244c770e23b85930cfd3362737e11fd5cf  build/installed-root/kernel.base
```
