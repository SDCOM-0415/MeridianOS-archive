# 受保护登录与固定普通命令：混合源码离线试链（2026-12-27）

**仅宿主，非 main 来宾证据。** 基线主仓 f28e665e26c7f89f30cbce1398c5ca2494ab5437（树 10c16068a22bd5528895d66d59799dff0db2b706）。以 78e97e2 为共同比对点，对照未发布诊断源码 45db40a2，按源码与文档白名单合并 37 件；四个文件的六处文本冲突按原父级检查分栈、原失效优先顺序及回滚逻辑处理。独立索引复放得相同树 `72a7be8c13a816dc86512c4810782fd9f703e67e`，不是主仓提交。此树仍含挂载尾部调度等诊断实验变更，不能作为仅接入登录的差异或发布依据。

## 先看边界

- 四档一律 `INSTALLED_LOGIN_PIN=0`，无独立批准、无生效会话策略，未用旧签封、未新签封、未读账号输入、凭据或批准文件。4 个未签封的 PE 模板仅用于链接核对，不是来宾测试配置。源码先拒绝空批准，预检失败撤销并在 init 之前返回；四份目标代码中预检函数唯一正常返回均为 false。不可由此声称通过认证、服务就绪、登录或命令执行。
- 从源码看，即便将来使用独立批准，策略 3 也只允许普通 Shell，不向子进程委派身份；策略 7 才可能在真实兑换、完整绑定与时限检查成功后委派受限直属子进程。普通策略仍是 24 B、两个参数，只有获准时才可能领到 46 B 的三参数启动块；定位值本身不是能力。两种策略在本试链均未执行。没有匹配当前构建的独立获批部署封签及会话策略证据，不作推定。
- 不启用普通命令 IPC、命令观测、HOME 写入或其提供者。不跑 QEMU、不接介质、不签发生产权限、无截图；不改变路线图，不能替代双固件或重启持久化验收。

## 方法与结果

使用 GCC 14.2、Clang/LLD 19.1.7、Rust 1.85.1。目标仅 `installed-root-programs`，串行构建，版本 dev，REPRODUCIBLE=1，SOURCE_DATE_EPOCH=1798050328，受保护 PS/2 编译参数仅为离线占位。共同开启 PROCESS_TASKS、SERVICE_TASKS、NATIVE_CONTEXT、NATIVE_GATE、NATIVE_SESSIONS、NATIVE_HANDLES、PTY_PAIRS、NATIVE_STREAMS、INSTALLED_AUTHORITY、EXT4_PROBE、PROTECTED_CONSOLE、INSTALLED_PS2、INSTALLED_LOGIN_FILES、TRUST_RDSEED 与 INSTALLED_LOGIN。下列每档各一次顺序构建、一次独立无缓存源码检出重建：

| 档位 | 未签封 PE 字节 | SHA-256 |
|---|---:|---|
| login：受保护登录代码、普通 Shell、无命令 | 747,520 | `723bc664be924711e0791c52fcdc571f9c1160722b5fb9184aadfe14ef572443` |
| command：固定 mrdargs 和配套 Shell | 764,928 | `c370db096cc8d9028a9ddde60bb1dd4dc9a31645272f460eaeb381584642618b` |
| diag：command 加登录、输入、READY、I/O 诊断 | 772,608 | `26c458e9a345e31b79bd5fed6ce76244fe66baae0f40f512438b86afde7c1da3` |
| group：diag 加队列分组编译选项 | 773,632 | `ae8c6fcfda969efc73d4ab715cf99d268e4b782faa35ecade8579c6833756d0d` |

- 4/4 干净重建的最终 PE 与对应全部 ELF 摘要逐档相等；每档 5 个 Rust 中间对象也逐字节相同。**保留失败**：首次在 command 档执行全部中间对象原样 cmp 时，C main.obj 于第 5 字节不相等，原检查退出 1。按 COFF 头实查，差异仅在 TimeDateStamp 字段内，未改写原物；四档 C 对象实际变化偏移从 0 起计：login: 4,5；command: 4,5；diag: 4,5；group: 4,5。不声称全部中间对象逐字节一致。
- 相同的 init、mountd、deviced、logind 贯穿四档；切换 command 必须换独立的角色 1 Shell 与额外的 /bin/mrdargs。五个固定 MRDSYS 角色未增加，额外槽不是服务。四档分别核对相应 5/6 个独立构建摘要都在阅读器、进程账本和 PE 内，未混入另一 Shell 摘要。各档 7 条登录注册/预检引用，命令档另 7 条借用、调度与地址空间封装引用，均有唯一提供端。
- 静态构建检查：C 头 96 条断言以 GCC、Clang、Clang x86-64 COFF 三档编译；Rust 登录侧 95 条、消费侧 38 条断言以 x86-64 Linux、UEFI、none 编译，核对大小/对齐/字段偏移/授权常量。另以两种命令配置和三种 Rust 目标核对访客请求码、槽数、记录布局，6/6 通过，仅类型无数据。源码比对 13 件关键授权/程序文件与正式基线一致，安装会话文件只多诊断事件。十项缺前置或无效配置的 make -nB 均按预期拒绝（退出 2）。
- 不把静态顺序、符号存在、摘要匹配或预期拒绝视为用户态调用、认证、存储或调度的动态证据。

### 构建所得用户程序摘要

- native-init/init，8,377 B：`30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe`
- native-mountd/mountd，7,852 B：`1db04b33904f378f4241fbbd952c6a5408d136586225c0593588988f42f0c5af`
- native-deviced/deviced，7,669 B：`d5b1b1266d5f49cc5bd4c39ebc9cac785ebf810da659716299303cecbdf580d3`
- native-logind/logind，7,711 B：`72c395d3315d152ca59a31aff2a0aa8a3fc26d434f2384685343f5d53ef1c38c`
- native-mrdsh-command/mrdsh，16,384 B：`26f12602208084de7a02d5f9c287434b7609fb9a3c3c50d6b813b969a8bdbd65`
- native-mrdargs/mrdargs，5,714 B：`4b1c134fa32caf00cf6a4a9e70930ca5057f26245c5e70da4b9d29bc6a520664`
- native-mrdsh/mrdsh，16,384 B：`c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a`

### 原始日志 SHA-256

下列为原始日志摘要。每次 make 计划与构建均成功；首次中间对象比较失败及原因见上。仅保留摘要和结论，不归档私有输入、原始日志、二进制或工作树。

- login 顺序计划：`2c01f4c550628a718967bc98d640b8e9f7a435c906e57d0e3be39520a74e9e80`
- login 顺序构建：`5caed94fafbdc2fbfa21565028e6a1403125c806b22220f7246adeb0eff9fc8f`
- login 顺序摘要：`e39f40a05384f941a0eff821faca41cfe433f3984c76866e006742e2e0c245e5`
- login 干净计划：`158ff6dd58d4d407e6d9003649fbb5804cad325fdb0df138f1d28e2c7448e275`
- login 干净构建：`acbaef708a9e150d336f516c220ac6b2a7eebd24771a2df0db56fd42241e55c4`
- login 干净摘要：`e39f40a05384f941a0eff821faca41cfe433f3984c76866e006742e2e0c245e5`
- command 顺序计划：`33c2adab666ef305d9eddc46c5cd4002b36f99ec20fb9f357f382e043a69f376`
- command 顺序构建：`7a955b9c66e1cee74759074f8dc390a02af7eec82b57789995038db1b282e274`
- command 顺序摘要：`30d10937e4f0f36017a8943098fd3f500e1f933d27ad7054e2addff560219c22`
- command 干净计划：`88b5dbe835a5ee5d82373d21e5b48a2882be1d05bcad3ec7e61e6079f55b3a14`
- command 干净构建：`773852bededf268fa3d0d378a66052c5dc2decf85304a61130d571b16b7bb462`
- command 干净摘要：`30d10937e4f0f36017a8943098fd3f500e1f933d27ad7054e2addff560219c22`
- diag 顺序计划：`0ff4d1260e59c9ab59464b2258a7ad70e743234363866f802bd107b59cc28d9e`
- diag 顺序构建：`5247e8d0e0bd6c8a4efc1e285d83f5921d46a2e4cf3283c0cb3a3ae4610a53a0`
- diag 顺序摘要：`fc1fe362d27ff4c76833c760df0bc898209e3c5e7c9b6fd25637d12d4fae0a75`
- diag 干净计划：`3ddb4050ab9307b2f3f2e2fbd05e635e163dd7500ea988afda038540dc96040c`
- diag 干净构建：`70557ffb01cf329d93c69b67a77004b9981b2f521b3cb7d4bb12d51c6d971f8c`
- diag 干净摘要：`fc1fe362d27ff4c76833c760df0bc898209e3c5e7c9b6fd25637d12d4fae0a75`
- group 顺序计划：`381a54d68567dca28fd22890a1ea8842fcd88b73455205e128afb0d3809eb704`
- group 顺序构建：`276f1fba90dc9f5c7380b3c7fc66ba320374d67f2c3496501a300ae2409a839e`
- group 顺序摘要：`2f6b4203876935718edc0a56379ac2cced9ed7beda1ed0da52a368eb8f761c87`
- group 干净计划：`7fe9c08cecb3e850ceacf524e99a7717da9dd97a87f4d95169f71d44f3397124`
- group 干净构建：`06156b2c2edd9fe1861d759609d738d21bf08542e069a6853a8d40fc55dd010a`
- group 干净摘要：`2f6b4203876935718edc0a56379ac2cced9ed7beda1ed0da52a368eb8f761c87`
- coff-initial：`831bf1bfcbd6640093d95172eed87cbfee7b7266b5336a624bdbd77f973949ae`
- audit：`ecd1491d9ecb38352cb53da64fa4664878f876019e1f18985bf885fb4fad47b9`
- layout：`dee379fee154328a0ae6672e6b714449b3f0873f7536fdce3735855167e12133`
- visitor：`33376ecb6638e05a3298c8df063121741f17577490bdf477ab30942b09d0687a`
- negative：`40009b1e85f48fbec893b72aefb973c2bd27635814f5fba0a1b974b1840eb5d3`
- scope：`6a339e8f4cbfead8598dce80ebce97dd6f8f09db226ea1e96dd87f2e789ca635`
