### 发布授权与受保护终端：宿主交叉复验

2026-12-26 UTC，x86-64 Linux 容器。基线 4f962fad0e1fb45389f66591985109b15aaf685e 加本批的授权和受保护终端模块，未加普通会话改动。先逐一核对两种只读夹具中的五个部署 ELF，随后使用 `bash host/build.sh OUT && bash host/link.sh OUT && bash host/check.sh OUT FIXTURES`。真实启动授权、进程/调度、终端独占和撤销代码；硬件、CPU 回合、登录凭据后端是宿主模型。没有输入任何按键或运行来宾，夹具封签仅提供只读布局，不是该组合的来宾验收；无画面。

- 早期授权版本的普通正例通过；用新版断言跑旧授权版本时 116/144 通过，LATE_RECORD、REGRANT、REVOKE_CONTROL/MOUNT/DEVICE/LOGIN、CRED_BOUND 共 28 个断言失败。换本批配套授权实现和对应封签，保持同一组断言重跑。
- GCC 14 + UBSan、Clang 19，两种 HOME 布局各 36 例，最终 **144/144** `resources=clean`。缺设备、缺核验方或不能隔离：`status=4 state=1 tty=0/0 backend=0/0 turns=0`。正例 `launch=3 bind=1/1 sample=1/1 ready=1/1/1 init_up=1 stop=1/1/1 waits=3 negatives=18 parent=257/0`。设备中途失效和撤销登录授权均回收原租约，未重开输入。
- 两个只读样本前后 SHA256 不变，A `8dbfd4d17878c810d72babf532ba67237abe1e0e25c73a67ffe639f91a009a6f`，B `3952b1363e3cd1eb0043cc87842c5a0ae6e3d98425136bbc0175b0fda6e8cc8b`。全量日志仅留 SHA256：

```text
8cfc83523560d65d3844233f952eed081f6dcf1a451d8e141bd6aa560f5e82a2  初版普通正例通过
e08225c0e808f2992b3edda40c59363677c3598f9b2165731581daa9321f5623  旧授权搭配新断言 28 例失败
6ad2e2ba89b72b14cd0f58b7289b53d223a4de77c839943900a748e8de49f202  正式对应授权全 144 例通过
6d1afa925eec495c9e1372ccf93639eef2cc3cdb46a8607ae03ec8ee85e9e90a  初版组合编译通过
193a0c4aca551e805e70678d9f7492ff59453dd89104fa93ea84b3dbaa0d14d8  本批组合编译通过
17170c1012bc3b84beb58d50c3b06685f0fa88fe7d8dfc24a4fa00c6f4946280  两轮宿主 Rust 编译通过
f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d  三轮宿主双编译器链接通过
```
