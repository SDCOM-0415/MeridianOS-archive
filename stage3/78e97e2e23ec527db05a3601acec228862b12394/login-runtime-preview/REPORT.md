# 登录运行时阶段记录：真实服务就绪，登录未通过

日期：2026-12-26 UTC。正式源基线 `78e97e2e23ec527db05a3601acec228862b12394`；未推送登录候选树 `0c94670856d4e6783479dc38bf1c48c5fa0ab9dc`。本记录不表示该候选已经交付，路线图未勾选。

QEMU 10.0.13 q35、SeaBIOS、单核 TCG、断网；只接只读双引导光盘及布局 A 的新人工 ext4 普通磁盘。测试账户和批准仅本次夹具使用。未使用真实账户、物理磁盘、录制或重放。用相同固定虚拟硬件和相同人工介质对照两种 CPU 配置，先核验卷与五个实际静态程序，再从根卷启动。没有公开凭据、派生记录、原始介质或全量跟踪。

| 场景 | 结论 |
| --- | --- |
| 首次启动命令 | 串口路径含分隔符，QEMU 在入客前退出；修正测试命令，不是来宾结果 |
| `-cpu max,rdseed=off,rdrand=on,enforce=on` | 随机模块报告 RDSEED 不存在，拒绝发布 init；核对只读块统计，零写零刷盘 |
| `-cpu max,rdseed=on,enforce=on` 初测 | 密码学随机模块成功启动，真实根卷、init 与三项服务就绪；到专用登录界面，OCR 超时，未输入密码 |
| 同上，固定字形识别 | 真实 Name / Password 画面匹配；输入合成口令后未进入用户会话，init 停止；普通登录不通过 |

双固件光盘已通过离线读取验收，但是本轮尚未完成 UEFI 来宾正向测试。未验收普通命令、HOME 持久写入。不把三项服务就绪或出现密码提示当作登录成功。

```text
RNG v1: unseeded (RDSEED absent)
INSTALLED: login approval, protected records or entropy unavailable
INSTALLED: no service grants; launch denied
RNG v1: seeded (RDSEED, HMAC_DRBG/SHA-256)
INSTALLED: init task scheduled; awaiting service outcome
INSTALLED: init and three services signalled ready; no login implied
INSTALLED: init departed; reason=258 code=0; stopped
```

## 原始记录 SHA-256

- 启动器错误：`20b8530fdbef3ca37e79b5cfc96fb7d3f43796239c827bfb079e0fab2f19d857`
- 无随机源结果：`4b53a384ee4b9840316e8e7ac4563b61c90eeb7cbc333eb9b322643bd658599a`
- 无随机源串口：`76d6b2e45b16b7c15f76aa7706f4e38cebc2a196a1c9afd1fd3f3e5544be30ca`
- 无随机源画面：`4560d8be05f2fe87be28b0aded577fbda655882e3c68dbdcbbf66be5d485b507`
- 初次正向启动串口：`e6374172539ef9250239a81b5ee695c893c4e76edb79b771a33f6d0d5badcab0`
- 固定字形测试串口：`e6374172539ef9250239a81b5ee695c893c4e76edb79b771a33f6d0d5badcab0`
- 固定字形测试 QMP：`77f278b2ebd7994a873ef4618b15d8d1add3201b2b1cbcfdf46f72b0fe07aac0`
- 名称提示实际 PNG：`f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993`
- 口令提示实际 PNG：`0676e27fcc6dd227c16d53993a19491b2bf4b45464745415ae1f6aa0cc237bcf`
