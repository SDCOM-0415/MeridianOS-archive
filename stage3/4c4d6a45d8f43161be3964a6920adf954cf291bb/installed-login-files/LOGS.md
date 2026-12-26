# 关键行

仅为宿主模型；不输出受保护记录、账户值、密钥或核验材料。每类选一条，完整日志只列 SHA-256。

```text
PASS private capture layout=A exact=400 reads=450
PASS private capture layout=B exact=400 reads=611
PASS issuer lost during capture, cleared=400
PASS caller denied: retired=1 cleared=400 writes=0
PASS reviewed=61/61/61 layout=B pages=7223 writes=0
v3 combined: 60/60 host cases; 80/80 invalid media cases rejected; no writes
profile reenabled bytes=654848 login_records=1 sha256=9dc68907094998ea1a3cd1000457275035f93536f5da43eb7aef31a4849a8e7b
profile off bytes=641536 login_records=0 sha256=5ad9d06e55f0d19a36e8c690d4e71986df8a1e47ec295abc03becc4b31963bb8
profile back bytes=654848 login_records=1 sha256=9dc68907094998ea1a3cd1000457275035f93536f5da43eb7aef31a4849a8e7b
```

完整日志 | SHA-256 | 结果
---|---|---
`before-1.sha` | `328bb0f6549afc55b3b71511a028b8fc76818089a29350b50f6e7924cdd603d2` | 本次介质初始散列清单
`before-v2.sha` | `ad87778b11a06dbb577a44ed00a364c6d452b446cf49c0982acc8d9a1584be98` | 本次介质初始散列清单
`before-v3.sha` | `5bdb5fb87ea240689c75216dee68ead040b00be6eda25c90e2cc51120b98d783` | 本次介质初始散列清单
`config-deny-1.log` | `39d379c407fcf5a465959c789329f2e356d5e290acdec059d7b6462ebcf9aaa6` | 预期拒绝
`config-deny-2.log` | `72df38f8ac38dd739580ada0f28c9fb6adce73e311c04a6d80c25c0075437989` | 预期拒绝
`ext4-compare.log` | `f6eb4095fc0ce4b2677d712f7765b7d90bbeffdd1d287e537f4eff97d0f49f14` | 改前后关闭档对象不同，代码段合计减少 9 B
`ext4-sections.log` | `0b7dfe6db7e1a77fd19f82b43b242bc84f58b7a10f3aa5d5832f18ef1afc51e7` | 改前后关闭档对象不同，代码段合计减少 9 B
`files-off.log` | `a8c1d7ce20669bd4691aa6164905a88ca68121f59bd0232252fef8f95c6cbea0` | 通过
`files-on-v2.log` | `08cfdb240e0e7731a38b306bbdf4b259be4abc79adfc24d6b21165ad5b6d7fb1` | 通过
`files-on-v3.log` | `66c952c1fe884290439de5b3584a888a917c08fd6d494afb600a36a5be6dea42` | 通过
`files-on.log` | `66c952c1fe884290439de5b3584a888a917c08fd6d494afb600a36a5be6dea42` | 通过
`fixture-1.log` | `32395d56ef57781aabcb9851058f7092a3b6e76f96ceb12da0f2e520a55bce10` | 通过
`fixture-v2.log` | `844c5a0b8e8ea3675a01310a1be66aa95e6325ecbd62143fe7813d1fbacee51c` | 通过
`fixture-v3.log` | `dc6b3c8087a545555307e9067d3b3a3e4758b83b0cd7f3c1626ad40d5e7e2665` | 通过
`host-build-v2.log` | `17170c1012bc3b84beb58d50c3b06685f0fa88fe7d8dfc24a4fa00c6f4946280` | 通过
`host-build1.log` | `17170c1012bc3b84beb58d50c3b06685f0fa88fe7d8dfc24a4fa00c6f4946280` | 通过
`host-first1.log` | `0a962b9dbd926eb10bdffc0ca7cc970d80574c3c0fbd93b8804f7b7474f386ba` | 通过
`host-first2.log` | `a3cc6c6fe35645b5732adf8a8ae87cabf098946cf94a0c613bb127da194a6566` | 通过
`host-link-v2.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 通过
`host-link-v3.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 通过
`host-link1.log` | `f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d` | 通过
`matrix-v2.log` | `04c6bd8ba8222481c2e8343766676dcbb3b021bd1971622a0b9faf1377daf46a` | 60/60 符合预期
`matrix-v3.log` | `887c5cbbbb3d1281fdee7a7cf066beef9b4218c6399143993b196800955ce919` | 60/60 符合预期
`neg-media-v2.log` | `484d7cda2f9132e566b3e923dff08baca3d433795661d8d09bf33f0568f51bb7` | 80/80 异常介质按预期拒绝
`neg-media-v3.log` | `1b4afae2d9eb94377c634ddb74b44de32578926796d43d412a177c54d9b36851` | 80/80 异常介质按预期拒绝
`pre-source-comparison.log` | `04124a0e6fb451a1efc5bb54cf004fd51e8a9805f3ebc9a47dba299e0ccdf698` | 改前与改后散列不同，跨源码常量断言失败；已另作同源码回切
`pre-source-off.log` | `f9b1f9457041e368ca517d8ad6a6bba5b58b7be1e8f19a8b3fdd816021c38a84` | 通过
`profile-back.log` | `b9b3f9b259c09722590a016a044931352969cdefbadb7b2a6445edb69ee63269` | 通过
`profile-off.log` | `f9b1f9457041e368ca517d8ad6a6bba5b58b7be1e8f19a8b3fdd816021c38a84` | 通过
`profile-reenabled.log` | `fb4799ba4088462dc0889b6a2ca13cc15f7e8d0642e399f00229b707122dae0a` | 通过
`profiles.log` | `fd8ee38d7357bf9b270a07c678e4bee492c07d48433352db8e4033b80d6e01d7` | 通过
