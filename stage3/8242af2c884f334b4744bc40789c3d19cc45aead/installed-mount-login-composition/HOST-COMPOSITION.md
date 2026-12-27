# 根卷服务等待与普通登录：未签封组合检查

- 日期：2026-12-27 UTC，Linux x86-64 云容器。正式基线 `8242af2c884f334b4744bc40789c3d19cc45aead` / `5d22ac6f9a90b4710cbc918e01180a684bbe65f7`。分别重放先前宿主审核过的登录核验任务所有权候选（相对旧基线完整差异 SHA-256 `54c56b91554816e9b6a3f7ed0f2244a0d1568d1b3c20a550204119fd9c9e33f7`）与挂载/设备服务有限接收候选（`f49c901d6bc37a20881b60de45fcc5de4f6602628a90fd1a17cd659dd4353c6a`），原补丁未改。用 `git apply --index`、`git diff --cached --check` 和 `git write-tree` 独立验证 27 个路径组成的私有树 `dc10de7e4f794e93ed6a77a6479ae84408052e72`。
- Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2；沿用可重复的 freestanding sysroot 与固定构建工具。构建命令见同目录 OWNERSHIP.md，把 `-j1` 改为 `-j2`，依次 `INSTALLED_COMMAND=1,0,1`。仅用非真实 PS/2 构建占位且 `INSTALLED_LOGIN_PIN=0`；没有批准文件、实际设备、介质、输入、凭据或任何封签。逐点检查预检函数仍为 false。
- 模板依次 759808、742400、759808 字节。比较两次命令档的全量摘要列表：PE 与 6 个 ELF 逐字节相同，非命令档 5 个 ELF。编译/链接结果不代表服务真实启动、普通用户会话、抢占/IPC 或跨重启持久化，也不代表这一组合已合入。未运行 QEMU，截图 0。
- 真实双固件试验需要独立认可的发行输入与同一审批边界，候选若修改了二进制须重新独立核对，不复用旧的封签或使用宿主替身取得生产权限。

```
command 759808 bytes
login 742400 bytes
command-again 759808 bytes
5f5c7ab4e14fe03f311140161c53059ca887e94dde3ae32ca4beb1a21544c0d3  command-again-build.log
b2caafcab736f68416a0842d797a8266cfaf892e48e76dc2677c72c32ca3bc65  command-build.log
dcbe9889981834e917513058b859f8662dd2c6141c08ccb16af8eddf4a6cf784  login-build.log
d4d762b6f648785d4f9c499ed575113a96384ef7eca99b41bb0f200bc8d6934b  command-again.sha256
d4d762b6f648785d4f9c499ed575113a96384ef7eca99b41bb0f200bc8d6934b  command.sha256
249681ea4d30f3f28da882ff1ac540259f7a9a9bf3930f57282187cc730f36be  login.sha256
```
