# 3A 独立合流预检

2026-12-26 UTC，云端 Linux/x86-64，宿主编译；未运行 QEMU。正式主仓基线 7a539d1d589d629071f59324c4829b125a8d6786，预检树 cfc2f2fdbdff8d5e87dbca1ce4dda98ce6b1e493，未发布。

顺序重放专用停止通道、普通命令、输出桥、HOME 回调、登录服务、PS/2 有界轮询。源码差异校验通过。设置 PROCESS_TASKS、NATIVE_CONTEXT、NATIVE_GATE、SERVICE_TASKS、EXT4_PROBE、NATIVE_SESSIONS、NATIVE_HANDLES、PTY_PAIRS、NATIVE_STREAMS、PROTECTED_CONSOLE、INSTALLED_AUTHORITY、INSTALLED_LOGIN_FILES、INSTALLED_PS2、TRUST_RDSEED、INSTALLED_LOGIN、INSTALLED_COMMAND、INSTALLED_OUTPUT 为 1，保持 INSTALLED_LOGIN_PIN=0；运行 make installed-root-programs live-resources installed-root-base。未注册写入设备，未授权会话。

| 产物 | 字节 | SHA-256 |
| --- | ---: | --- |
| 部署模板 | 767488 | 953f777cf4da5902bf827bdbd0311f90031ddc1d2d8ab70b51f34705d6bd28b1 |
| 输出版 mrdsh | 16384 | 6972009ea7c9bb46bbe8e875059ea7e60bac7d3b6862ea25eef399ef7d8d781 |
| 固定前台程序 mrdargs | 5714 | 4b1c134fa32caf00cf6a4a9e70930ca5057f26245c5e70da4b9d29bc6a520664 |

只确认上述构建及链接，未执行普通命令、未启用登录或来宾存盘，无截图。稳定的服务启动和双固件端到端验收仍待完成。

完整宿主构建日志 SHA-256：d16fe1340d89ab68928188839acfd40dfd5279299be994aa63ffb2a411140571
