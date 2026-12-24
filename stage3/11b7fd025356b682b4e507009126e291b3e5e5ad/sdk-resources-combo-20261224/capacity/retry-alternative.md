# 双开体积替代方案排除（未采用）

2026-12-24 10:20:35 UTC，Linux x86-64 本地容器，Rust 1.85.1，lld-link 19.1.7。原始对照 98d2166bb10d69d1e4d11c518c73eb93fb9cd333 在双开时 Live 超限 512 B。只在该构建的临时副本中，保持 IPC 原优化，单独将 service_plan.rs 从 s 改为 z，探索能否避免压缩热路径。外部 Makefile 仅对该对象追加 -C opt-level=z。没有改源树或 6884e8d 候选。

```sh
nice -n 19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 IPC_CLOCK_QUERY=1 SERVICE_RETRY_POLICY=1 -f Makefile -f ../../tools/try.mk -W src/kernel/service_plan.rs unit=service_plan opt=z build/live/BOOTX64.EFI
```

**失败，不采用。** size 文本计数 6571→6298 B，BSS 1672 B 不变，但该对象产生新的 memcmp 未定义依赖，安装 PE 即链接失败，未得到候选 Live，无客机或性能结论。没有额外引入运行库。保留已验证双开方案与其宿主成本说明。

```text
lld-link: error: undefined symbol: memcmp
>>> referenced by build/obj/src/kernel/service_plan.rs.obj:(_$LT$service_plan..service_order..Receipt$u20$as$u20$core..cmp..PartialEq$GT$::eq::hc3c2138524b7e514)
make: *** [Makefile:1029: build/esp/EFI/BOOT/BOOTX64.EFI] Error 1
```

原始 plan-z.log SHA256：84a0cd668c7dca567692112df5a01cbad0a0fc05035f974051da4c662bd79915。
