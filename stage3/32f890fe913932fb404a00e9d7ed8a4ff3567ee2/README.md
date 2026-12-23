# S3-SDK：可重定位的 x86-64 SDK 预览目录

产品提交 4f74dbc03ce4c6a65960f6bf3cb572a29f0843d6，树 8fdee486a0369e6b3addea8123ce7dc3ec320907，父 45dde12d08b4019fe032d24c955ab65c803190e9。持续 x86-64 执行机，固定 Clang 19、Rust 1.85.1、GNU ar 等，详见 build/tools.log。固件冒烟 TCG，无 KVM、真机、远程 CI、标签或发布。

make sdk-dist 产出五个独立文件：两个头文件、原样静态字节库、构建说明和 Rust FFI 声明。ABI 头声明布局版本 1、预览、ELF64、SysV AMD64、两个明确目标和唯一字节库能力；没有加入库代码或新符号。确认新目录和旧输出的静态字节归档逐字节相同；没有内核、默认 PE、NASM 样本、ISO/USB 编译或运行接线。产物不是 sysroot、CRT、核准公共 ABI、POSIX 或可运行的 Meridian OS 应用。

## 复现

1. 从同源树两个独立检出运行 make -j3 BUILD=build/dist-a sdk-dist 和 make -j3 BUILD=build/dist-b sdk-dist。在不同独立工作路径构建，禁止让已准备好的内核或 Make 测试缓存进入 SDK。两输出目录逐文件核对，静态归档与前一批构建一致。可将本次解包 SDK 放到任意新目录。
2. 用 bash tools/consumer.sh EVIDENCE SDK_DIST 从仅存在五个文件的产品 SDK 目录复制到一个含空格的独立 SDK 路径，再在独立应用目录中构建。C 与 C++ 用 Clang 真正 x86_64-unknown-none-elf 目标，和 SDK 的实际归档用 ld.lld -r 静态合并；核对 ELF ET_REL、无入口/程序头、预期五符号、无未解析符号或系统调用指令。两个精确对象另静态进入宿主小程序验功能。Rust 使用包内原始 FFI 声明；本机裸目标所需 core 未安装，实际尝试失败 E0463，所以只通过安装的 x86-64 SysV 宿主 no_std 可重定位合并和宿主测试，不能视为验证了 x86_64-unknown-none。未下载工具。
3. 在相同最终源码干净目录运行 make -j3 --jobserver-style=pipe BUILD=build/stock all check 和 make BUILD=build/stock smoke-uefi / smoke-bios。工具由当前 Make 固定 SHA 校验；使用 tools/screens.py 保存真实 QMP PPM 的无损 PNG。确认没有 SDK 输出树，无新符号，原 NASM 样本相同，展开默认/ISO/USB 依赖图不接 SDK。CPU 固件 smoke 仅回归原系统，有既有临时 Virtio 写入和还原；未宣称 SDK 在客机执行，也不把 ISO/USB 干跑当启动验证。
4. 对证据解包后执行 sha256sum -c CONTENTS.sha256 与 python3 -B tools/audit.py。产品目录另打包成确定性归档，实际在另一独立路径解包后重跑第 2 步。没有附产品运行样例、图像、大量中间对象或本机绝对路径。

首轮负结果：裸 Rust 目标缺 core（如实保留）；宿主 Rust 消费夹具私有模块使严格 dead_code 检查拒绝未公开的 ABI 常量，改为测试模块 public 后验收，产品未改。
