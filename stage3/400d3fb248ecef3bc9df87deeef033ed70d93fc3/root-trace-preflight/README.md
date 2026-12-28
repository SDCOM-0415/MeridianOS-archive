# 最新根卷超时观测档：未封装宿主预检

2026-12-28（UTC+8），主仓 `400d3fb248ecef3bc9df87deeef033ed70d93fc3`，树 `408441bc843cf0d5287efe57fd34905973c2c722`。隔离 Linux x86-64 宿主，无 QEMU、KVM、真机、实际介质、截图、部署或认证。
 
使用同版本 Clang/LLD 19、Rust 1.85（UEFI 与 x86_64-unknown-none 各用本地原 sysroot）。在精确源码树执行：

```sh
make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 \
  INSTALLED_MOUNT_PERIODIC_TRACE=1 installed-root-programs
```

在全新独占 0700 目录，用同构建的宿主工具运行 `bash preflight.sh /绝对路径/本次源码目录`。两步均退出 0。模板 655,360 B，early 4,112 B；实文件包括五个原生角色，工具逐一接受同版静态映像并生成 1,680 B MRDSYS、九个正文文件（含清单副本）。

未调用 pack/seal，不公开模板、清单、计划或介质。还缺同版独立核准的六行 MRDROOT、配套封装件的单独全长/SHA 与只读介质；真正发布 init 还须实际可信终端和认证后端。在此范围没有可能观测运行时的首次或周期读超时，未声称修复，不勾路线图。

原始日志 SHA-256：

```text
9516982e0fcd6b31868997d4a147503ee748fcce161f89d0e6df98c97feb9188  build.log
470411ce82fc1a9c6c42421d47471573cf845a71f63ad6801ee7268588090801  preflight.log
```
