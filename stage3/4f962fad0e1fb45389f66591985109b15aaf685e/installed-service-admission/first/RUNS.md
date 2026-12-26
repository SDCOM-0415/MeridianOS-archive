# 全量运行记录摘要

仅保存全量输出的 SHA-256 与结论，不分发中间物、宿主环境路径或整份输出。

- 早期用户入口基线 74ed260f7b15ff4c8db295905fb5225c2c94f896。
- 初稿基线 7f63a93831b3cc1d54edeb74495f85198baf70ed，联合树依次为 6585d632b5a5e626d2dd1fc9eb13b1fece685252、28151f92ea1ed56296528d4bcd0c92e8171cca21、ef7a0dd10c75fa751c16206b6bd618bd3d513736。
- 最终基线及受测源码树见 [REPORT.md](REPORT.md)。前版结果不替代最终重跑。

| 本地记录名 | 全量输出 SHA-256 | 结论 |
| --- | --- | --- |
| `entry-original.log` | `151859a3592b13c8f44e60d119b7274ea7f4500537ab953f91e4cb593c106ab6` | 失败：LSan 无法在本容器的 ptrace 下运行。 |
| `entry2.log` | `dee86868d94c77f95560e02b650da3d4e30c73457f7cee2a5d1dedc8e09ee170` | 禁用 LSan 后两编译器各 461 例，含 123 例参数。 |
| `target1.log` | `096f409981a52523d1480315e3e38b4f5d78dfb2665739546c3bbdd6f44b92cb` | 早期部署目标对象编译；检查到无宿主支持的额外运行库引用，非链接通过。 |
| `target2.log` | `d45cc25275f283805dda4d2ef18a5c4e9e04b10109b39ae0379f5946d5465909` | 改为有界逐字节核对后重编对象；链接见 combined-v0。 |
| `combined-v0.log` | `eb091da45350945ad549e26fb74bef4955f1bb62dccf74884d05094dd5f53d85` | 7f63a93 + 存储权限 + 初稿：部署程序和专用 PE 链接通过。 |
| `fixtures-v0.log` | `c807fcee4f9ed061ae9d139600644d22abca0b4fd61aad179f9d84b2afcda16d` | 失败：PATH 中没有 mke2fs；不是已验证的介质。 |
| `fixtures-v1.log` | `0985391aa578f77ff0985f9a82d4ac7a8bace8428362896ee27eb277573ca8ab` | 使用 e2fsprogs 1.47.2 和 util-linux 2.41.5 后，A/B 两布局通过。 |
| `host-v0-build.log` | `88daa65d476ba99bceba217f03432370a7ee28e0c77eeb368d5709de588f8b92` | 失败：宿主夹具 idle 重名，且缺少停卷声明。 |
| `host-v0-relink.log` | `e16f4c6b584e8960a41404457f48694dbbb0fb737b6a42314a71af34038a9b54` | 失败：宿主链接缺少 SDK bytes.c。 |
| `host-v0-relink1.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 补齐夹具依赖后 GCC、Clang 均链接通过。 |
| `A-test.log` | `1c07ad535037eabec27f42aeb2632c28f06b51fd6dd11a6bdfcf4ca8fbaaff20` | 首次单布局联测通过。后续显示日志的 tail 参数有误，不影响已记录结果。 |
| `joint-v0.log` | `fc4e16a5c52d43e0f8206882d0b14b0fb6f91a0a54c3c79353116c5035a30339` | 初版 32/32；不代表后续门控或等待。 |
| `combined-v1.log` | `2b73d4c67e66dabe8cd3404540c0c96071ce763c3c1d2ae7e2a883055641dadd` | VFS 归还边界及挂起复核加入后，部署档链接通过。 |
| `fixtures-v2.log` | `5d44940b25e995a21f2ad5b1f48acee7709dd1c6b104995d3543be9a0a167a34` | 新 PE 及五程序两布局打包、seal、verify、文件系统检查通过。 |
| `host-v1-build.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 两种宿主校验器链接通过。 |
| `joint-v1.log` | `53ace97803a45befe45b4138c8affb0c16f8e2d8c2ee375b726cf65c27d9783a` | 增加等待场景后 52/52。 |
| `budget-v1.log` | `ffc3271627f885119aea85a50da30938ff1c2aa482223f86ee482eb4fb03ba07` | 增加部署专档资源上限后 PE 链接通过。 |
| `fixtures-v3.log` | `5845720bc1bed746f39c3ebee2cbfd9dc5ca626a35d24cdff6f360a1251fef29` | 新容量档 A/B 两布局通过。 |
| `host-v2-build.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 两种宿主校验器链接通过。 |
| `joint-v2.log` | `8a2a59432e189c94a0fbb48932890e5d0d8a6017fcd878799090880dd2e55ced` | 加入容量场景后 56/56。 |
| `verify-e040.log` | `529b0ff62bf0b166a99219944bc50cb3f61a7382537abe9324a8698856ceb7cd` | 重放 e04072e 后干净构建通过；PE、五个程序与前一容量版逐字相同。 |
| `verify-e040-pty.log` | `95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502` | 配置拒绝：REPRODUCIBLE=1 时不能另指定 BUILD=build-pty。 |
| `verify-e040-pty1.log` | `05df9f3141ccc3ade5c1ca12adc55f03bc62ef15d027675509cf7c85af27d3e9` | 单独源码副本保持 BUILD=build；叠加普通标准流档链接通过。 |
| `entry-e040.log` | `dee11d21919738db10a85b0d704769420a2422f066dcc427815721dc290fb762` | 精确受测树的用户入口两种编译器各 461 例通过。 |
| `env-e040.log` | `826b73fb84b22b967bde3927e90d0fa66cc445c71402d04550a6cd393a6d8169` | 环境、基线 SHA 和受测 tree。 |
| `fixtures-e040.log` | `5904d803472ef652fc4670854eee23b74368ce348b7e961da1689602f453d7ce` | 同批部署记录和两份普通文件，A/B 建卷及校验通过。 |
| `host-e040-build.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 同树两个宿主校验器链接通过，IPC 事件、发现开启。 |
| `joint-e040.log` | `84cb646513a8dd9cff29d35302cea5e2f34de4a8eadd107c244296fbab6a2367` | 76/76，含四组合各 331 个身份/资源拒绝和 6 个耗尽/中途失败。 |
| `profiles-e040.log` | `cbaedf3927b12357ae72f2e75abb2a6fea391a142553d0f5c8963c3f4b1e1a19` | 双来源空缺 4/4，普通及部署两档 IPC 各两编译器 64 轮通过。 |
| `abi-e040.log` | `ec53f85a67feda96d8544316b55726da587de127092b4089dfe712180bffe736` | 初查不完整：尚未生成普通 scheduler 和 ipc 对象，不作隔离证据。 |
| `ordinary-e040.log` | `c52ea8341ff4c786d920c6dbbaf03e184baa9240cee1a8b39d95d5d6e4cc4aa5` | 分别构建普通 scheduler.c.obj 和 ipc.rs.obj 通过。 |
| `abi-e040-1.log` | `b75349a8cce7632c3a9b9c840ecb34bbfce2614a82d21fc3305971cc634c8ba6` | 普通/部署符号分离，IPC 对象 BSS 分别为 5768/11400 B。 |
| `check-e040.log` | `e550567176380a9b65ac048a2885259c8ccae97e0c3c8864e6f981bbcb4c4899` | 通过：结果数、源树、跨基线程序对照和读后介质摘要。 |
| `isolation-1.log` | `32b89f23c3f069357c0197f37bcc0617a646e2dc51e375bdcd5808cd462e1041` | 逐档构建、链接输入、普通与部署符号、开关回切均通过。 |
| `isolation-1/default.log` | `67e4d7b6122727ceab01155c4c5002cc7e07d2aa9b667678d522c7c0d1d0caef` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
| `isolation-1/00.log` | `0fc8a71eda8e81efd299e8cb8e718458e9c3c37aa9ba57d27b80768d713743e6` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
| `isolation-1/01.log` | `48b0bd8121638773a1925b8e4fb332b1ae4fb392ae1999b29acf2b210e690a05` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
| `isolation-1/10.log` | `879bcbf8e5e8feb4f8e3f141747d828e551040b82d49d368be2f1127ecfc28b1` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
| `isolation-1/11.log` | `f93bd6974f1acdcd84e0620f67dd3ce1b6d327d9de745bbe5db8305257e74a23` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
| `isolation-1/noext4.log` | `0ebf19857a7d22f4d83145890e092c6e7a9b1c42ddccbe3c0cad0c1d2d74eb57` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
| `isolation-1/back00.log` | `4711ed512bfd41770f73d59fb83e02abe8f04861eed124f1cdac8b1b6f1ad06a` | 通过。对应 PE、入口和映像借用标记见 KEY。 |
