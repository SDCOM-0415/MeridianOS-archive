# 3A-2 维护终端内核 IPC 时钟往返

主仓来源：[MeridianOS a3d5249](https://github.com/KSL-SERVER/MeridianOS/commit/a3d5249bca46df4ca118c72198431e55e0421e62)。
主仓父版本：`5a461d9f8b346aceedd50556803ea8487feec8d5`。
实测工作树提交：`cdaa3b77e52db454a9f6be2b71c838907034553a`；源码树与主仓一致：`59e71b5d43c5e475fef5a7ea568e1a778b7718bc`。

证据包 275 项含 90 张实图，指定源码、首轮失败和默认产物均核对。
只证明可信内核 FIFO 和维护 TTY 非阻塞观察，不证明用户态或跨进程。
