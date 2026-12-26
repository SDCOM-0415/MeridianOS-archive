# 宿主运行记录校验值

仅保留整份原始日志的 SHA-256 和结论；本页不含原始路径、归档二进制或磁盘。

日志 | SHA-256 | 结果
---|---|---
`build-baseline.log` | `8190fcc52efc17a06be352765687e75833c9fec25ed82f5efa57ce5e011d1f8d` | 前置失败：原子服务 v1 链接未通过；升级子服务 v2 后通过
`check-v2-default.log` | `573c1042ea8500a299db7f8b19e1a3f5894344acfd6d06b3748fe56b64bf5791` | 通过
`check-v2-ordinary-on.log` | `6f30c34b48266396b086b3ba81cfeadc047a5a89ee86be7567026d032d111d63` | 通过
`check-v2-restricted-again.log` | `cb6ec3a09a816a77a87a69accbbdf69130b964bf6d358f56430b392713556ef6` | 通过
`check-v2-restricted.log` | `cb6ec3a09a816a77a87a69accbbdf69130b964bf6d358f56430b392713556ef6` | 通过
`check-v2-return-on.log` | `50f7393349d73003a5be7bd75d02b007b6702ca67f6d6c3b186ae4401a3d96f3` | 通过
`check-v2-stream-on.log` | `f4099d2e0f75c1b6d1039ffee624e34bbe0d89d65de5515ac418a0eb79872e05` | 通过
`first-NONE.log` | `6ce60b98090a282de0e54af1a53d3efa964afb9e681fb4a2f540dce865ae8960` | 旧版单例通过（含预期拒绝）
`first-NO_CRED.log` | `05c2b6be9111cbd76f3ef58d3a110ded6ee76bbf178326212e432793be2753d6` | 旧版单例通过（含预期拒绝）
`first-NO_TTY.log` | `559591a22932d6fc21af710383f6713a8c375726233ee186883be65387e5bf52` | 旧版单例通过（含预期拒绝）
`first-OK.log` | `8cfc83523560d65d3844233f952eed081f6dcf1a451d8e141bd6aa560f5e82a2` | 旧版单例通过（含预期拒绝）
`first-RECORD.log` | `4f13cc7640aff522c43e09bb9c4bacc7dc62006abc814c8a64d306d278fb5fe5` | 旧版单例通过（含预期拒绝）
`fixture-1.log` | `a8e959500efa25f04c6e4ca9c8317d1bec70675da951f92a5abe614921beb0ed` | 前置失败：旧工具与当前模板不配套；同档重新构建三目标后通过
`fixture-2.log` | `d97eb1985583ce2fedbccce9b57ad54ab5cf6a1f5a78203009abcb7ff6d4692e` | 通过
`fixture-3.log` | `f971d75f0990c9cf432f7571c9a647c1fc910f8da5e64604c462b3ef42061d3b` | 通过
`hostbuild-1.log` | `17170c1012bc3b84beb58d50c3b06685f0fa88fe7d8dfc24a4fa00c6f4946280` | 通过
`hostbuild-2.log` | `17170c1012bc3b84beb58d50c3b06685f0fa88fe7d8dfc24a4fa00c6f4946280` | 通过
`issuer-1.log` | `43b3dc30f6dfd323753ccb6ba1a50282d45fe94a84ca24402d86da92adaf850e` | 通过
`link-1.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 通过
`link-2.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 通过
`matrix-1.log` | `6f5d62c268d476157cd2e8366b8de27c6024cd330f7ef147c25dbe887a92684b` | 旧版设计 112/112，无失败
`matrix-2.log` | `7249e57ee5bc2d4580931323a0b0f5cbb2ba5f2126dd4c0a968028aa0865f81a` | 独立 v2 136/136，无失败
`mixed-1.log` | `7a62c02b9b1757767949c67e2ed38f463b7c25e612412d842e980f1a9adc4768` | 逐角色构建不一致 10/10，全部按预期拒绝
`pe-2.log` | `a7df7f9860707b8d15dece6fa6849db9cb3acff3d425ae7794f824f386f856a9` | 通过
`pe-3.log` | `bba5879e41c0f471ccf365aa5aee3760763217b866a2f63c69fc276642d929ed` | 通过
`prior-2.sha` | `eb5f0f78cce19e12a05ecba37956e4d0984d69a7901aa822bd14f8a012c66462` | 人工介质初始散列
`prior-3.sha` | `09111f2543784c7c19972cbe6cca6146eafb564ec5af70e47d39565248ed263f` | 人工介质初始散列
`profile-v2.log` | `a379cf8b48fa240de7e15b7a62a9457d2e27e2cb33daeb16abb7acf0282c6303` | 六次构建、五次预期拒绝通过
`reject-v2-bad-value.log` | `3777da6a82dd33382ac9b0092189edf72672ec7729d9985c518d95b31e73d4d1` | 预期构建拒绝
`reject-v2-clock.log` | `47bbcc8b588f6e6facb071ed907c8799978f125fb458487219dc52c5590c6500` | 预期构建拒绝
`reject-v2-missing-guard.log` | `d1415ac7ad72a80ebec3c9282f44b816890130ece4660984da8856c747a93ddb` | 预期构建拒绝
`reject-v2-no-storage.log` | `d1415ac7ad72a80ebec3c9282f44b816890130ece4660984da8856c747a93ddb` | 预期构建拒绝
`reject-v2-wait.log` | `47bbcc8b588f6e6facb071ed907c8799978f125fb458487219dc52c5590c6500` | 预期构建拒绝
`v2-base.log` | `05f0e134f8fa6bb0706beee1c14477e7f10eafe35c7bcd880ac80abe7df677b3` | 前置子服务 v2 基线校验通过
`v2-base.sha` | `b3e284d2446be029e5655c2b9fd72101b8c0f40495e9e69f46f44ba8bf2c28d6` | 前置子服务 v2 基线校验通过
