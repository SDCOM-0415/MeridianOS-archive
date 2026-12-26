# mountd / deviced：受限只读绑定入口（宿主）

- 2026-12-26 UTC；主仓归档提交：`4f962fad0e1fb45389f66591985109b15aaf685e`。单项基线 `4c04320df9a30aafd49b00ce8e94b5b8d34011d3`，树 `0a16d09e0475fd88f901c778ee67ed4a7ec9aa8d`。独立复核的 5 文件补丁 SHA-256 `092e26aed3a1925e0c5f76c7f416f7ac04e24bd984209b3b40fff47ac9ff38e3`，重放树 `a292aafa84a4ff3a05d213db217bcaf5c7058f1d`；不是其他内核改动合流后的整树验收。
- Linux x86-64 容器，GNU Make 4.4.1，Clang/LLD 19.1.7、GCC 14.2.0、Rust 1.85.1。只用宿主 CPU；没有 QEMU、加速、来宾画面或截图，没有连接真实磁盘或网络。
- **通过范围**：部署目标可重建、静态 ELF 合法、同一份 C 对象在宿主经替代调用适配器执行协议，旧 A/B 人工根的配对拒绝及原存储提供方/IPC FIFO 对照。未执行任何目标 ELF，未证明新五程序配对、真实任务授权、阻塞唤醒、从根启动、登录或 Shell。没有据此勾选路线图。

## 入口与构建

启动头、唯一精确路径、空环境、INFO、PID、三个互异的本地 stderr/就绪发送/停止接收句柄均须核对。只读槽 1 是查表键，不是权限；不从公开 PID、argv 或普通消息取得绑定。部署入口以有限绝对期限 READ 一次整 160 字节，再按角色收 184/120 字节整条观察。设备绑定末 72 字节须全零。首次有效观察后仅非阻塞发送一次 8 字节 `ready-v1`，只接受 7 字节 `stop-v1`。授权、映像、角色、代次与通道方向仍要内核逐次核对。底层 BIND 不作为用户调用，旧的显式绑定核对函数不进部署 ELF。

```sh
make VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -j2 native-storage-services
readelf -hlW build/native-mountd/mountd build/native-deviced/deviced
llvm-nm build/native-storage-services/{service,entry}.o
llvm-objdump -dr build/native-storage-services/entry.o
git diff --cached --check 0a16d09e0475fd88f901c778ee67ed4a7ec9aa8d
```

两次从空的 build 目录构建，两个 0444 ELF、六个对象逐字节相同，再次 make 无需重建。实际 Rust early_elf 规划器各报告 2 段/2 页，入口 0x8000001000，无 RW 段。汇编引用 `mrd_storage_entry_v1`；部署 service.o 不导出 `mrd_storage_v1`。Clang 另加 -fstack-usage 重编五个 C 对象，均与原件相同，20 个静态帧报告合计 1200 B（两角色一起，入口 472 B），不当作实机栈水位。两份变更文档检查 78 个本地链接、其中 23 个锚点和围栏结构。

| 部署文件 | 文件 / R / RX 字节 | SHA-256 |
| --- | --- | --- |
| /sbin/mountd | 7792 / 568 / 3696 | `8fa932bb25e7f544829ad0a92609139801a8ac540ed25784de08caa625d27eaf` |
| /sbin/deviced | 7609 / 568 / 3513 | `924175a5f0ca02eaa6342dd3afb55a0914d1ec5bc34236891bc2a4ad8f7ae724` |

## 宿主协议与旧卷对照

以下是本次外置临时夹具的执行记录，Q 指验证目录，F 指旧封签及其只读人工样本。不是主仓内置命令；不归档夹具、中间物或全量日志。

```sh
bash "$Q/qa/elf.sh" "$Q"
bash "$Q/qa/run.sh" "$Q"
bash "$Q/qa/compat.sh" "$Q" "$F"
bash "$Q/qa/compat-run.sh" "$Q" "$F/final-default"
python3 "$Q/qa/links.py"
python3 "$Q/qa/verify.py" "$Q"
```

实际 SDK start_pack、Rust native_abi 启动块生成/解码/返回核验；模拟调用交付。矩阵覆盖退出 0–11、缺少权限、身份错误、通道重叠、角色错配、绑定短读、过期、时钟倒退、观察短读及错误序列、撤销、错误停止消息、不重复就绪；A/B 每角色各 256 组变动循环，设备绑定尾部逐字节检查。下列每行均为一次结果；重建后再跑，矩阵及 ELF 静态检查日志分别完全一致。GCC 仅 C 侧启用 ASan+UBSan，关闭泄漏检测。前两行另各含 8 次旧显式核对入口测试。

```text
PASS gcc-sanitize cases=1524 good=1036 expected_fail=488 calls=64482
PASS clang-Oz cases=1524 good=1036 expected_fail=488 calls=64482
PASS native-objects cases=1516 good=1032 expected_fail=484 calls=64406
PASS layout=A total=36 paired_negative=3 no_source=1 directions=1 host_core=18 loss=13 unchanged=1 writes=0
PASS layout=B total=36 paired_negative=3 no_source=1 directions=1 host_core=18 loss=13 unchanged=1 writes=0
```

旧人工卷 A（HOME 在根内）与 B（独立 HOME）只读打开，磁盘映像运行前后 SHA-256 分别不变：
- A：`0acd10caef2f433ebb88bea7bb44e69a14033f44f6ae7c917b71d8009fca5b45`
- B：`4f4e2630b443cebde8d29826fdca4d7c63362f449ab45a15879fe8adc6cdf7a3`

两卷旧 mountd / deviced 的 SHA-256 分别为 `a9fb656dff7f5f7fab1dfbc19253602156a8735696a2539f9a724aabc2e56ea3`、`4dfe3c94e7d21f6e1c25dfce782c67e38fefe4826573d1bd9aff305fc9afba1a`。宿主编译只替换预期 mountd、只替换预期 deviced、两者都替换时，旧卷内容与 ELF 掩码仍为 61，但配对掩码依次为 29、57、25；均无有效授权视图、无交付。旧全匹配对照中不注册授权源，照样拒绝：

```text
PASS not paired: 25, no lease or delivery
PASS no registered issuer, no grants or delivery
INSTALLED: no service grants; launch denied
```

其余对照在**旧配对**上读实际 GPT/ext4、复核视图，使用合成时钟、任务、凭据和请求适配器，在宿主连接新入口的原 C 对象与真实存储 broker、IPC FIFO。A/B 各角色正常路径各 1 次取绑定、2 次观察、1 次就绪、1 次停止；每角色另 8 个签发、读、就绪期间的错误代次/身份、失效、过期或端点错误均未交付就绪。两角色同为本地 1 时仍不能借用对方权限；每布局另 53 次跨角色、方向、重复、畸形或空队列检查，含首次观察前不得就绪、子不能伪造停止、父不能假扮子就绪，以及 13 组读取或就绪期间权限变化等检查。每例均回收 16 个主体与 8 个端点，保持零写。

## 异常与原始日志摘要

第一次尝试第二构建目录 `BUILD=build/repro` 被现有 Makefile 以 `REPRODUCIBLE=1 requires BUILD=build` 拒绝，退出 2；保留第一份结果后在标准空目录复建通过。初版汇总器只接收 PASS 和布局标记，误拒已有的 7 行拒绝诊断；改为逐布局逐行核实完整预期诊断及次数，未改程序或原始结果即通过。

全量日志只保留 SHA-256 与以上结论。外置夹具摘要按 `LC_ALL=C sha256sum * | sha256sum` 计算，含提取的宿主夹具文件。

```text
7c97716a78aa5a69b4c0ed8d80666f141f17bd3b97970c8d1780b76069831b2e  build1.log
2a3a6b7847701f3fb6d02e88aa928c46957e87feb66ab9b16c8ff405b76e62eb  checker-v0.log
27db092732bd3c5609fd398f8e6aab43e80d239325d763671c7e1e47ee363cde  compat-1.log
7b059cff68a437390c9f782fdd8b346f8f53500a1b9a5253c5cb08df395b74a3  compat-build-1.log
95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502  config-repro-denied.log
14a609303a0846e589e960f1fe12853d3666d937dd5d6b58b8d6063053a7d1a8  elf1.log
14a609303a0846e589e960f1fe12853d3666d937dd5d6b58b8d6063053a7d1a8  elf2.log
d6f37901b8977f84d4a714651b4a6734df54d750583cf5736ea5bc24b0812e3e  env.log
e82db07e3e1490de6591b18d895c23c6984f35ad6cb195404de577a3adfcaa31  links.log
e4ca5d4454cc7f2af66ee19fbe97192315bf036cca60a35a6798bc4a00979e2d  matrix1.log
e4ca5d4454cc7f2af66ee19fbe97192315bf036cca60a35a6798bc4a00979e2d  matrix2.log
3d89000a2f03e44799f6a4b58c8531e41d05be4f1a458b38af6d86be983378db  replay1.log
167b0ba439d82ca6a09b21488f500e3c14942c4219b5d10523c51e1f58b13609  replay2.log
0d00d9c9c0948d11ebefd2fb0922350b4462c517a09e7ef4b9e84d58a384b449  verify.log
c75776e8b9276cff2f1a38467f15828e3bbcc961ace57d6412f6dda85ada8688  qa-file-digests
```
