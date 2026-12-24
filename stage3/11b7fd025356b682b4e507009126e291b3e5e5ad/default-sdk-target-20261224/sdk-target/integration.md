# SDK 共用目标配置在审阅树的实链复核

独立源 `abd7d4034b5db17d9962cc559c67c078d2ee031d`；实际整合本地 `3118fd701544508b395118e2b37581c46ade290f`、树 `644fe2b1e811136abe938462cea57c14fa8ea9be`。2026-12-24，隔离 x86-64 Debian 宿主，Clang/LLD 19.1.7、Rust 1.85.1，通过两个复制目录的真实 C/C++/Rust 编译、8 个静态可重定位链接和现有模板对照。ET_REL 无入口和程序头，保持重定位，不是在 Meridian 执行。

实链使用外置验证 `tools/test.sh integrated-wave8 <整合源码>` 与 `tools/negative.sh integrated-wave8`，12 类不支持的构造/清理节、真实 C++ 隐式构造，以及空归档、工具失败均明确拒绝，不留下成品。原 3 归档和现有模板对象与旧实测相同。整合正向/负向原始日志摘要分别为
`2756de84c92766be319c0ad6a67c2e4f6d569827e57f27558f17ea5c1a42f4ac`、
`333b3d0e0e0edd38178ed14692503525bbf129b91796d9d042f2326b3cc3ca37`。
