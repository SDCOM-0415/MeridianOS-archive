# 3A-4 / S3-RUNTIME、S3-SDK：双语言裸目标与独立显式清理预览

发布前候选基于官方 main deebc7c06c2644b25ff9e494f7ae44f58fa7586e（树 fc745a834e2471c7ba9b476ad603ee099090c48f）。本地候选 31fe7b7e5501ce5d3afa410c659d6179d0945712，树 071ff4866433aa13957b8da17d0c3fb14d6a5856。首轮 0451e7d2c839bdcf3a22c94a9dbff46d02dcaec3／98d5bb7465d8e1e7048a4b590151d0930a1d6096 另存。时间和工具见 build/tools.log；本地宿主，不进 QEMU 或任何 Meridian 运行入口。

## 独立工具与双语言验证

在临时目录复制现有 Rustup 安装，为固定版本显式指向官方 https://static.rust-lang.org，使用独立 HOME、RUSTUP_HOME、CARGO_HOME 运行 rustup target add --toolchain 1.85.1 x86_64-unknown-none。原工具链目标清单前后逐字节相同，仍只有宿主和 UEFI；原工具链用同一 no_std 源编译裸目标仍实际报 E0463。安装后的官方版 rust-std 提供 core 和 compiler_builtins 等。清单记录官方 release URL 与期望 SHA-256，另记录实际安装文件摘要；不包含工具链本身，也不借宿主 core 或自定义目标代替。Rustup 仅准备外置工具，make 及 SDK 没有安装动作。

C++17（Clang/LLD 19.1.7）和 Rust 1.85.1 各在自己的裸 x86-64 目标编译等价纯函数，调用复制目录中的同一个已有字节库；函数用有界 strnlen 及明确的无符号环绕算术。两个独立 SDK 输出、复制和链接都重做，两套结果分别逐字节相同。readelf/nm 证明 ELF64 x86-64 ET_REL、无程序头/入口、无未解析宿主符号，且无动态链接/初始化/异常/TLS 节。缺字节归档的负对照仍有明确未解析符号。另在宿主构建并运行同源码的独立等价对照（4,097 个输入），不计为裸目标运行或子午系统执行。

## 可独立交付的 C++ 库

make sdk-scope 生成单独的可复制头文件、文档和 libmeridian_scope_v1.a，默认构建及旧字节 SDK 不引用。同步调用的显式计划最多 8 步，调用任何函数前完成检查/快照。按序初始化，仅全部成功时执行普通工作函数，逆序清理已成功步骤。失败初始步骤不被该库清理；主失败和第一个清理失败保持独立，后续清理照常继续。没有堆、全局自动初始化、线程/程序入口、系统调用、文件或 GUI。实际 C++ 对象通过 C linkage 链接；另有 C17 消费者静态链接通过。目前没有为此清理库发布或测试 Rust 包装；Rust 真正验证的范围是上面的同一字节库。宿主 ASan/UBSan 测试覆盖满容量、空计划、非法后项无副作用、首步失败、中间回滚、工作失败与清理错误并存、完整逆序及原计划被回调改动时仍用合法快照。

## 复核

从本地精确检出，启用固定宿主编译器后，可从源码根运行 bash tools/check.sh EVIDENCE BASE_COPY ISOLATED_RUST_ROOT。BASE_COPY 为同官方基线树的另一个干净检出；ISOLATED_RUST_ROOT 含 rustup/ 的临时根。该脚本只构建两个独立 SDK、检查 ELF、运行宿主测试并比较 make -n all iso usb 的旧/新计划；不运行实际内核构建或 QEMU。线上主仓未变更；无需推送、打标签、发版或触发 CI。外置归档不含主仓构建缓存及二进制测试程序。

首次只读核对远端遇到暂时的 HTTP 503，同 URL 正常重试后确认精确新父。独立树上重建了两个 SDK 目录并重跑所有链接、宿主和负对照，两个可复制 SDK 与六个裸对象的摘要均与首轮相同。产品压缩包解开后也与新父上生成的 scope 目录逐字节核对。
