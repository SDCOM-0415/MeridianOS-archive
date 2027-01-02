# 开发档真实核验线程、拒签和清场

北京时间 2027-01-03。主仓 `92ab5564888d3c4f33215051454d6131a46abdcf`、Git 树 `caf3f764b411ac68ba61f04f979506c9b53f93e4`。在 q35/TCG、单 vCPU、256 MiB、无网卡、无 KVM 的独占 QEMU 窗口顺序冷启动。布局 A，同一受控 128 MiB 只读盘，每次单独使用开发档的一次性批准。只向独占 PS/2 控制台提交本批新生成、用完即丢的合成输入，不涉及实际账号。禁止会话及 Shell 的原开发策略未改，生产档不链接该诊断。

| 固件、测试 | 实际诊断 | 全窗盘读 | 写操作／字节 | flush |
|---|---|---:|---|---:|
| SeaBIOS，有效合成输入 | verifier checked; session refused; cleanup confirmed | 15812 | 0/0 | 0 |
| SeaBIOS，不同合成输入 | verifier denied; cleanup confirmed | 15687 | 0/0 | 0 |
| OVMF，有效合成输入 | verifier checked; session refused; cleanup confirmed | 14831 | 0/0 | 6 |
| OVMF，不同合成输入 | verifier denied; cleanup confirmed | 14331 | 0/0 | 6 |

来宾四次均从真实根卷启动三个服务、显示前后两个隐藏输入提示，实际走专用核验线程：`Checked` 只在原结果完成并重新核对后接受，`Refused` 来自独立策略拒绝会话，`cleanup` 只在实际清空核验站、会话临时状态、控制台及原路由复位之后。出错、超时与没有日志不等于口令不符。**没有正式登录、会话、Shell 或用户写入**。每固件两张最终画面逐字节相同，保留 [SeaBIOS 清场 PNG](bios-isolated.png)、[OVMF 清场 PNG](ovmf-isolated.png)；画面只证明输入已隔离，清场由实际诊断标记证明。所有运行体前后盘 SHA-256 `717ea47c121dd35f2b5b11719495df9fb3e331436ec90841ad3edc301b45c46b`；OVMF 的 6 次 flush 是整窗计数，不顺序归因，不是写入。

```text
INSTALLED: init and three services signalled ready; no login implied
INSTALLED DEV QA: verifier checked; session refused; cleanup confirmed
[不同的一轮]
INSTALLED DEV QA: verifier denied; cleanup confirmed
```

## 夹具与构建

- 开发档构建和独占只读启动参数沿用[真实首读与就绪取证](../../ecd633ecdde8627ac63951a82bc58a3f0f0cbc82/root-dev-init-ready-detail/RESULTS.md)，显式 q35 TCG `-cpu max,+rdseed`。用原工具 manifest / pack / check-system / seal、另目录 verify-system、原版 GPT/ESP/Legacy 双路径读回、ROOT 空槽校验、及 e2fsck -fn 分别核对合成夹具；源数据不会被当成批准。kernel.base 775168 B，SHA-256 217446a9234c6020b92390bd34f2780107deac78ac59871a143d58705718ab63，封存 PE b63b1b8011dc5d26da14981d1c2b1336dbd24aab44c36d9f555cc1f3b42f173c，清单 1e503c7abc61020f664194a5ab06b6d0904fd31fe9d6c74a5f6810ae786dc9de。
- QMP 辅助程序先验证两个已知隐藏提示再分段触发 PS/2；不记录键值、账号、任何输入、临时申请号或响应内容。合成输入短暂保存在受限夹具目录，逐次使用后清除，原始盘、记录、外部批准及工具缓冲均不入仓。首次试跑的 Python QMP 读取器在第一次接收时参数不正确，未发送按键，也未计入正式四次；修正后使用新一次性输入。预检的 OCR 对位实验未启动来宾，实际运行改用固定 ASCII 图元比对，未把 OCR 文本记入日志。
- 宿主[诊断顺序测试](trace-test.rs) O0/O2 共 20/20，覆盖提前输入、拒绝与核验完成的分离、遗漏清场和重复读取。重放时在临时目录复制本提交的 `src/user/login_password/dev_trace.rs` 至同目录，用 `rustc --edition=2021 -D warnings -C opt-level=0/2 trace-test.rs`，运行其列出的十种场景。普通 `make all check` 通过（23 个 Python 项及原项目检查）；同组部署参数关闭开发档的 `installed-root-programs` 也通过，确认非开发 owner rlib 无该导出、PE 无新日志标记。
- 不说明原历史首读超时根因，也不验收布局 B、普通会话和 HOME 冷重启读回。没有制备 ISO 或发版。

## 原始日志和截图 SHA-256

```text
8106e61e529d5d59c3d85be4a4ee62947b7a1abff35759e1f149980c83f26115  bios-checked/serial.log
44ba7b56af6e352e4d125825185eb7210db47586b44bbdfee30853ec1b95d9af  bios-checked/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-checked/stderr.log
4560d8be05f2fe87be28b0aded577fbda655882e3c68dbdcbbf66be5d485b507  bios-checked/screen.png
3ed32829f606e56b63722038c48715b4b4994e398861631f28ef12196786d5fe  bios-denied/serial.log
8e697196a251f44007ab0a938f6e7ae40ae44fb17709c573726440df2616df9e  bios-denied/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-denied/stderr.log
4560d8be05f2fe87be28b0aded577fbda655882e3c68dbdcbbf66be5d485b507  bios-denied/screen.png
6819fd64e1eacf30a07c6e2215734d35997689b8d05b0b9fecc0b6323f184028  uefi-checked/serial.log
46fd58a99899210e99a08c9a621ab289fb27ce47194f7d582250426435d0f22f  uefi-checked/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-checked/stderr.log
15e0fc0dc7770466374ff99122a559a18d990030c030dea4c38c38a99b80e3ea  uefi-checked/screen.png
5122fa73877f83ff4996ac7411fb887d54255576d21ec4e74ebe92717e85c31b  uefi-denied/serial.log
e00663d50fdbb0cb2f57fd6d4f512f3239ef261355f914e1bb72ea69a15bf7be  uefi-denied/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-denied/stderr.log
15e0fc0dc7770466374ff99122a559a18d990030c030dea4c38c38a99b80e3ea  uefi-denied/screen.png
cb45dec9a3a0e375cf8f59903a00ccdb53d36d54d24002163b8ba4dd0c388852  bios-script-error/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-script-error/qmp.log
f27588e7636d775c9d144e61d4acff39452396ca6fa05b4a0fcf13a8b8b9b323  bios-script-error/stderr.log
7a171d48904a6fc84a618bdcd907bebd7b1831190c3d52f52a6d1d4e4d55c9e8  bios-script-error-run.log
69bd839cebe578c250e0bf51dbc88100932ea0fda92ac5da902231f20d97f96e  build.log
eab8d5938b10b903d4454bff822312edd747188be1b633bd6ba55594f99cb365  build-final.log
45156b9b200770f8b714d0072356f42edb9eba8f3320e1444bafbc594f62b4d8  stage.log
8737173bbbb5e069cff8c6d68fabe7dfaa4a10ea93a64c4cefb314c2494d3a53  ext.log
d38727b7a9045d65146f8bae25da4c47bc45aa6f08ca17b13a2c1384cf487329  carrier-build.log
0ceafc3016229d843e47ac9bb97d4fc4a98a4d147a90767c5c2aab6ed1d343d4  carrier.log
033cf106f2d2e4ff73ff68542f71233e4c697c6dcd3536662888c1709c63f2e0  final-fsck.log
8a6adae4246fe683e5b76f6f1b0441c86e8aac41173a6c9e7260a99167c9cbc2  launch-preflight.log
71392580c1c43eb54d58b8f7a9e6c4e13b815ae75cedb4cd3f317e251f407cfd  trace-host.log
22d30d1d37976ae606dec14066ea786b294f8cf5ebaca9ec8e1da565ea323e77  regular.log
b1fc20960cb285c657abeec7990c211bcc2d1e59e04f99be24fd9ee7fcb03764  nondev.log
```
