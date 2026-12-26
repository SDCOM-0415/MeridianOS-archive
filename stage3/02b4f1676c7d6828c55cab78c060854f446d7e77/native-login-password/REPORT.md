# 普通登录密码记录库 · 宿主与静态链接核验

日期：2026-12-26。主仓正式提交：`02b4f1676c7d6828c55cab78c060854f446d7e77`。核对基线 `e04072e929dc23b5abfca810cc4f4d28fba2c216`、测试树 `c064bd9a9c2bd132922632709329992880bfb2f4`。如实际集成另有改动，以集成复测为准。

**范围**：云端 Debian 13 x86-64，Rust 1.85.1、Clang/ld.lld 19.1.7、GCC 14.2、OpenSSL 3.5.10；仅合成输入。没有加速器、来宾、真实磁盘、用户口令、截图或会话。没有将库连接到生产凭据库、可用的用户态熵源、受保护终端或登录进程。未运行目标 ELF，不证明来宾吞吐、超时、堆栈上界、持久化、普通登录或密钥环。

## 最终树

- `make native-login-password native-logind`：裸目标编译通过。强制保留制备、只读引用、核验三入口，连同 SDK 内存例程做离线静态布局检查（未执行）。两段 R/RX，总长 18,684 B，许可原文仅一份，SHA-256 `9e63329b2a98790fad8e1fa717d873042898f8758a4e0855420cb055dae13d70`。仅为严格 SDK 链接预算，不是服务程序。
- `cmp` 比对同工具链、独立干净基线的 logind 和最终客户端，逐字节相同：14,258 B，SHA-256 `3a462155868b84dfff0376db7fc9d62eb092ab8dcc9646b9643ffad869b5134f`。`git diff --cached --check`、原基线补丁重放检查、四份文档中 90 个本地文件链接检查通过。
- [Tarsnap 1.3.3](https://www.tarsnap.com/scrypt.html) 开源发布包 SHA-256 与[官方签名摘要](https://www.tarsnap.com/scrypt/scrypt-sigs-1.3.3.asc)、同版 FreeBSD 和 Homebrew 记录一致。2025-02-13 历史签名匹配，发布密钥现已过期，未用作新版本信任。BSD 两条款声明、软件库源码选段与上游逐字节复核通过。
- Clang 19 使用 SDK 实际内存例程、GCC 14 使用 C 端 UBSan。两档均使用合成宿主 16 KiB 请求线程栈；各通过 [RFC 7914 第 11 节](https://www.rfc-editor.org/rfc/rfc7914.html#section-11) 两组完整向量和四次 OpenSSL 独立互操作。两种布局均核对：缺提供方、无记录、未启用、不可用的熵源、代次/时钟/终端变化、无效元数据和不匹配输入均拒绝。真实 logind 状态机使用合成提供方，每档两项核验请求中仅一项进入兑换尝试，兑换端一律拒绝，创建会话为 0。

## 迭代与边界

初期在 `7f63a938` 上完成编译、互操作、改用只读引用、拒绝未填充记录与内嵌原许可；移至 `e04072e` 后重跑。第一版树 `54efce195e3ccf757f63a36f5e3d750b17aade88` 通过宿主功能，另一次独立复编、Clang SDK 验证结论相同，但原始客户端字节一致性检查**失败**：公开共用元数据检查后 14,274 B，SHA-256 `cb8c07d2b762b1f922a985c9ba3bacdaf9155a8281b5c8f1a970a08797b5be2a`。仅标记外层内联仍**失败**：14,162 B，SHA-256 `8ba6afc0100e6ba55ed159d97150bb3208c637c127ad8201d286b55f2ece955b`。共同标记其私有普通身份检查允许内联后恢复原字节；逻辑保持单一来源，最终树重新编译、链接、比对和跑完两档测试。旧结果不替代最终复验。独立复编最终树也通过 SDK 严格静态链接、Clang 宿主向量和互操作、原始客户端字节复核。

命令摘要（主仓根目录，`T` 指向独立宿主验证夹具，`ARCHIVE` 是经核对的官方开源发行包）：

```sh
python3 "$T/source-check.py" "$ARCHIVE"
BUILD=build/v2 bash "$T/native-check.sh"
cmp "$BASELINE/build/native-logind/logind" build/v2/native-logind/logind
CC=clang SDK_MEMORY=1 BUILD=build/v2-sdk bash "$T/host-check.sh"
CC=gcc UBSAN=1 BUILD=build/v2-gcc bash "$T/host-check.sh"
```

关键结果见 [KEY.log](KEY.log)，每份全量测试日志的 SHA-256 及结论见 [LOGS.sha256](LOGS.sha256)。只保存摘要和结论，不附原始日志、运行产物、发行包或校验值样本。

## 主代理独立重复验证

独立检出严格复现最终树，重新复核官方源包摘要、上游软件路径的源文件、BSD 两条款原许可和 90 个本地文档链接。原始基线客户端 SHA-256 匹配，无生产程序或镜像内容改动；三库入口重新严格静态链接。实际独立 Clang SDK 内存实现宿主测试通过标准向量 2 组、OpenSSL 交叉核验 4 次，两种布局和 16 KiB 线程栈。合成登录状态机发起两次核验，只有一次进入兑换尝试，零会话。没有运行目标程序、执行 QEMU、处理真实密码或接入持久凭据库。

| 原始记录 | SHA-256 |
| --- | --- |
| 独立最终裸目标链接 | `9f477bca4c826d0ad2a876e34f9b3115cbbbcf1b628cad193ea3a8d68e40def3` |
| 独立最终宿主 | `5e58376210d75637d4f5fdf072d71dedcc27924beaab89893475dcb80487a6dc` |
| 独立来源与链接检查 | `866dad19abaecd91a3ff687e2dff8b98d97e40c0a0dc0b312557a7afc737d2c2` |
