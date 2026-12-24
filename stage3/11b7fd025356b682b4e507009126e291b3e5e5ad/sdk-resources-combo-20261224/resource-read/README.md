# 3A-3：Live 只读资源的分段读取

2026-12-24 · 独立 Linux x86-64 容器。实际检出 `03e4366387bcf1a87f4877dc9a8ead861d1906eb`，Git tree `f6cda833fc110542311b26f5994695a7ae880dd4`，父提交 `be56a8e21c38ff5936a9cd722e566acfd088eec5`。如发布提交不同，请按树比对，不把本次测试当成另一个提交的实跑记录。

**范围。** 默认关闭。`LIVE_RESOURCES=1 LIVE_RESOURCE_READ=1` 仅让 Live 维护终端按条目读取已经完整核验的 `FONT`（含 OFL）与 `LANG`。每次复制至多 32 B，命令至多 256 B，以十六进制返回。失败预载不公开残留数据；原 TTY 仍用内嵌资源。未挂载新卷、未持久写入、未新增用户态 ABI，不是完整系统树；不据此关闭阶段。

## 构建与宿主

- Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU Make 4.4.1。`make tools` 核对已固定的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 全部 11 项。两个独立干净检出各用 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [上述开关或不传] all check iso usb`。每次 5 个宿主程序和 23 项 Python 用例通过。
- 默认 Live 1,019,392 B；仅 Live 资源 1,021,440 B；加分段读取 1,022,976 B，距上限 1,031,680 B 余 8,704 B。两种干净检出的普通 PE 同为 477,184 B 且逐字节相同。对照父提交，默认普通/Live PE 仅 PDB 标识和内嵌普通 PE 校验值改变，代码段未变。开关在同目录往返，启用版 8/8、仅资源 5/5、默认版 7/7 成品哈希复现。6 种错误配置拒绝，另 8 种只核对 Make 计划，不代表所有可选组合均可构建。
- 宿主仓外测试：`cc -std=c17 -O1 -g -fsanitize=address,undefined -fno-sanitize-recover=all -no-pie` 编译真实 Shell、TTY、资源读取与既有宿主桩，链接原 Rust 宿主对象。独立进程覆盖正确、缺失、过短/长、头/许可/字形/语言和边界字节不符共 11 组，逐偏移检查每组 37,928 次带保护字节的读取，另测空输出指针。149 次双终端命令重组全部 37,914 B，与同版清单逐字节相等；另 2,048 次不同偏移与长度查询、20 类非法输入、溢出、嵌入 NUL、通配符、同名文件和编辑器回归通过。`git diff --check`、新增三语帮助的字形覆盖与文档链接通过。
- 独立核对 El Torito FAT16、USB FAT32 的资源、许可与 Live PE。隔离副本只改一个数据字节：ISO 启动 ESP 的 LANG 首字节不符，USB 固定资源名缺失。两者 PE 未改。

## QEMU TCG 验证

`qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none -display none`，SeaBIOS / OVMF；只读 ISO 或 USB、一次性 Virtio 测试盘、COM1、PS/2、两个 VT、QMP 块统计和实际扫描输出。每条路径覆盖 7 次语法拒绝及 21 次资源请求。正常镜像比对跨 1 KiB、跨许可/字形、短读、EOF、超界和两条目字节；回退只允许返回不可用。下列字节是各次返回总数，含重叠；像素为实际帧与独立字形模型的逐像素对照。共 6 条路径，7 次实际启动。6 条均在包含翻译表查询的测试中通过，合计 264 次交互和 114,240 个实屏像素。包括首次失败在内，7 次的两轮块统计均通过零写入、零刷盘断言；首次未执行前后读量相等的检查。本轮只实跑上述可选 Live 变体，没有另跑普通系统 make smoke 或真机。

| 路径 | 结果 | 交互 | 匹配字节 | 匹配像素 | 首个提示符后新增读量 B |
|---|---|---:|---:|---:|---:|
| BIOS ISO，原版 | 辅助断言失败 | 43 | 809 | 20,160 | 未比较 |
| OVMF ISO，原版 | 通过 | 44 | 809 | 20,160 | 0 |
| BIOS USB，原版 | 通过 | 44 | 809 | 20,160 | 0 |
| OVMF USB，原版 | 通过 | 44 | 809 | 20,160 | 0 |
| BIOS ISO，LANG 字节不符 | 通过 | 44 | 0 | 16,800 | 0 |
| OVMF USB，文件缺失 | 通过 | 44 | 0 | 16,800 | 0 |
| BIOS ISO，原版复验 | 通过 | 44 | 809 | 20,160 | 0 |

首轮 BIOS ISO 的读取和实屏内容离线复核通过，但脚本额外断言 `messages=media` 时失败。该轮只用了命令自带的三语文字，未请求翻译表。保留首次失败。其余五轮与一次同镜像重验加入 `lang unsupported` 真实查表，不改产品。重验及其他正常路径分别记录 `glyphs=media`、`messages=media`；两个反例均为 `builtin`。

```text
TTY1 OS:/> cat --resource FONT 23 16
75627365742c20646572697665642066
TTY1 OS:/> cat --resource LANG 16 16
0068656c70202d20e591bde4bba4e588
TTY1 OS:/> cat --resource FONT 21386 1
EOF
TTY1 OS:/> cat --resource FONT 21387 1
Invalid offset.
```

## SHA-256

```text
c2890828e15053df410bb35376177046c8fda4834eb58455056a3aad092eb98d  Live PE
216c5aaf448b8811882751e7ee41318787480a5ed248477ea3778de8cb55814d  普通 PE
01ca32cada38ebfa2ba9a3da49a354f34f5d58400a823b55df0da8454304d88c  MERIDIAN.RSC
b5ba3379854c6867e2ab2878bfe4a5dd45882f0ce4e9de6fe03b0f32676db7da  ISO 原版
7c32b2f1919bdbd8d07ad7d487763940ac0be0aaeeeea129af849b51ece92bca  USB 原版
37c191e19c42ace7a38f4f5d9974d391a9df65d3c649f6433d4d9a008e55e12b  ISO 反例
680256f39f77147f7262ebb1af762c1338ad05140360154b1444bb1ba04badc8  USB 反例
3b177263a9ecdad789e6a3bd79729af6318a95f910bb64fbb2c459485cb47d9a  logs/audit-all-final.log
6c97050f6bf9e73b5e97e401d5c24d3b656285cca25cadcbf52867d2eb90eaa1  logs/audit-all.log
4f7b7dd9572b960fd35dc2a71decf8710ba7af4cba1ca8a88cf581c93a8d9070  logs/audit-first.log
f97a50ea5f453949be2160b31ecd2be4bc3a129ce67105ce8c89ab6eac86ac3d  logs/compare-1.log
d920009209b3b7273d085e86143fdfdea8eb003888b02fb19333a54ff6edff32  logs/flags-1.log
6424692d9568e4480d1344582c4a78d551fa0db99cb7478e7230a6fe0423b416  logs/guest-focus1.log
5a73ccd073507a25f3b34c40308f0911847037621aa68d5f9dd903a70ced5421  logs/guest-focus2.log
8af33045b5be6503c0d5a3e666215f4a50042584fba1d8d8ae86da14c488e845  logs/guest-prepare-1.log
1cc9068b763d9129f0ca5699982208440d6f7ac08193a40c95c3bdec175835b3  logs/guest-prepare-focused.log
f13b7c051c6491445e4ba9ebb0cf51084a4f4b1a5a29f443ee924ae628115d8c  logs/guest-prepare-focused2.log
aa691835f2e8f5e12085896c07257f533dcb9be5975fad265772f2873fc5822b  logs/guest-retry1.log
df15ceb67aaee0207cc264ab5934d4851e0cfc4b74258a65415c7ee247145c80  logs/host-final1.log
e524adb35ef1eede352496954c8a7efae05da50ab3358a1b8b97e08b9f12914e  logs/host-preview1.log
819e381021918517a353f149776d984fc6864629fbfdff50ed6f7cd874e636e7  logs/media-1.log
ee196e5ece727f7bb5b49811f6a0019845b4b7ca9d8d6845ef522fec41c36962  logs/preview.log
3739f71c254714426bd87016b22da50789d7044f4cd0a4b88cdc017e8541bde4  logs/read-build.log
a058a5426192874296c381c4e2e54bb0fc3fc584fdce663daed14af3e9b75533  logs/stock-build.log
f21acfe4b25960be30b788fce8edefddc0e1e7a39dd54e981aad021b140c12e4  logs/toggle-1.log
6cdb15140a899eb31c0436aaf3b195f5f377f9ec59e80e609644996419076679  logs/verify-default-1.log
3e53ce42dbeed2b72b2883b4e91866110d4798c337687edc208a38e04c844633  focus1/bios-iso-original/serial.log
98c7b1e935b57002454998d12faf29c5896608114263a2cd25bb54611f315e3e  focus1/bios-iso-original/kernel.log
334d78c76d41f95898cf2205e45e2dcb33fc8a0135ed514fd04bb30f5c40750a  focus1/bios-iso-original/qmp.log
ef1f7615ed75a533bf1de9c15a6bd803d1f792b44db1162c190e37659ea8a03b  focus1/bios-iso-original/run.log
6c982ea90bba32519108905da824ce69e75d3ccfaac8f5564d0d1d390045170f  focus1/bios-iso-original/stderr.log
bce983e6a737926c7a24abce3306026f028a24225a9a735d11d8d47edd2c3f99  focus2/uefi-iso-original/serial.log
bebd91398ff873a24969064e1aabfa8debc2707493626ea1f395b4d03cee5867  focus2/uefi-iso-original/kernel.log
488df3dac919269e93008321798b399902ac55d1938238aa94d7d86ead5cb613  focus2/uefi-iso-original/qmp.log
1476debcbca1dd11af30dfadda81116a821bf52436cec1d4a32733a2eca69b40  focus2/uefi-iso-original/run.log
6fd0446f29946fbf0fef4f750046623969bce0a62e7e4e2e8a14b838d3b20ffc  focus2/uefi-iso-original/stderr.log
33dc73789a35befa7dd3f0dab0d7a7409bf9ac06cfb0e35ad06bfeb9c6136223  focus2/bios-usb-original/serial.log
18d8827ff444ea3d9eda0f1d98a49d8307149ec01fa938995ed1467195568ca1  focus2/bios-usb-original/kernel.log
a54c44a93f19cc490181ee66cdd3a50a5c92c827940e4976c6f9fe231181ca15  focus2/bios-usb-original/qmp.log
7b45e722bd9d5cbf870bc13d009552b0ed3a740014ba114e622a3f034de59bce  focus2/bios-usb-original/run.log
55c1f0aa42307ba7c41a08de27e4733a26a41dd4df2eb78def431c0d2978164c  focus2/bios-usb-original/stderr.log
168760cede9880e6d289c0c96a6974c6ea579588ba99800f3e8ab8edcada4e91  focus2/uefi-usb-original/serial.log
dc8d5832c8d8a2088261117f36b6884339f81ca66a2510960a161e922556fa29  focus2/uefi-usb-original/kernel.log
b55cb47fd14052b72bac0b333ed95e7004822e702e84481f17149579b5a07b9a  focus2/uefi-usb-original/qmp.log
43999bd84bbb4e7ef5cdd550c0f846fc838c4136297085f905a99bbf5e286d2a  focus2/uefi-usb-original/run.log
00df173b23ce92ad1045ea1678b8dc1a4dcc5fd20152400f1d70f96cd77f11e1  focus2/uefi-usb-original/stderr.log
ff1a48398506ea71454068c09fbc2eba9496c519884506ea7946d9b68e15aeb3  focus2/bios-iso-fallback/serial.log
89b5875b6be101bf92875ec61bb5bbe9581d030625811fcff12e087daf531a10  focus2/bios-iso-fallback/kernel.log
862f7349fabf5b788e13da4923b15bfce76ff47cc259c4766eaaf232d66f86b0  focus2/bios-iso-fallback/qmp.log
8af5cb797da5ce57e58e9e5885466a1d7f9fbf8e7f501633285604e69401ee51  focus2/bios-iso-fallback/run.log
f68335b720bcd0671055abf3b1391828e68d52fb5753940ce6554cc44893554f  focus2/bios-iso-fallback/stderr.log
0a5646b6ac4f8a7880cf02d148768930ad4fe091e43a266a81be5de14f0ff81a  focus2/uefi-usb-fallback/serial.log
75c305e5cf84e5b7af965c5105abd994a286fb424dec1faeb0453ae525e1aea5  focus2/uefi-usb-fallback/kernel.log
4ac2f2b1af3fb26ce8db62f78225ecbb131d0b5530497fbeb379149e8eb0e74d  focus2/uefi-usb-fallback/qmp.log
45b35ae96e146bc654ce1ecd88af66bca5f6b234e76547f61820c314e4627830  focus2/uefi-usb-fallback/run.log
b6e7a4c26cedad2c0990d583f71996e9cfa71a5c9f6bae1e25d76b72771094f7  focus2/uefi-usb-fallback/stderr.log
17266b3c9111f5c615834ebb798c8dfded9d65818b21c4ab6a134dfea1b8d464  retry1/bios-iso-original/serial.log
18d8827ff444ea3d9eda0f1d98a49d8307149ec01fa938995ed1467195568ca1  retry1/bios-iso-original/kernel.log
2befcf74400c658326caca83fd935fc602474c0d321c04464018548119f7f353  retry1/bios-iso-original/qmp.log
a9ae181efa0f72ba5c6bfc888ddba1e4e62a0d90782c7bfed8d0a94f38073f4c  retry1/bios-iso-original/run.log
98127af0ec4116a46fa45481de09f43ec485387b35641989b47eaf99c52991b6  retry1/bios-iso-original/stderr.log
```
