# 根代理独立复核与尚未覆盖范围

同一候选树复跑 `fixtures/check.sh`；GCC/Clang × LOGIN_FILES 开关四组均退出 0，完整日志 SHA-256 与 REPORT 中一致。首读观测档未封签链接复验通过；默认普通 PE 和 Live 差异只在调试 GUID 及内嵌 PE 的校验，独立复核一致。

补充失败记录：第一次默认 `make all check` 启动时取 pinned 工具被环境的网络规则拦截；一次自定义 BUILD 与可复现参数组合被 Makefile 预期拒绝；一次根代理抄录中间夹具触发已修正的 PROGRAMS 缺清单长度断言。后续正常完成限定范围的两个默认 PE 构建和完整宿主套件，未运行全套默认 check/smoke。未启动 QEMU，仍缺同版独立核准介质和真实启动凭据/登录交接；不得据此推断首次 READ、READY 或登录提示已通过。

原始日志 SHA-256（不存全量）：

```text
5109e226f4492997e03d5d4a56691b8ad55684d444f151f8da4c137b8ee07127  base-build.log
63fc7e62e070ba1a3ce6a2d7ede10feab208c1e2edf439e121375d5bd828084f  candidate-build.log
29a6b86d1fe8098b796e6a42170745a9790e04b3463a5e97c5a8b62b820d542a  default-before.log
4711739bd3c131baceb18e2bce883062d1a9c73dd488b2fb52de632cb72eedc1  off-pe-before.log
95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502  off-pe-after.log
5b2318e6bb50093d284e57babb648c5eb509fc032da96e2226af1a69482124bf  off-pe-replay.log
1deb4dc43f25c6a4a5569f3838a09b95586751e47e92d9c9d373c4c64de050ba  host-intermediate-assert.log
198def9a3bbdc92a6600f7479aebad2925b456e8070909066ce73beb360869da  root-final-host.log
```
