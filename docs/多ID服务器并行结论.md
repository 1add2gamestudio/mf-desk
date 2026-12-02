# 多 ID 服务器并行结论（M0 路线 B）

> 状态：**代码层面成立，实测未做**。以下结论只来自阅读代码，未在多台真实 hbbs 上运行。
> 代码基于 `mf/w2-network` 分支。

## 1. 结论

路线 B 在代码里**可以直接用**：把多台 hbbs 写进内置常量 `RENDEZVOUS_SERVERS`，客户端不填自定义服务器，即可实现：

- 被控端**并行**向每台 ID 服务器注册（每台一个独立任务）；
- 控制端把请求发给**当前延迟最低**的那台。

但有三个前提，缺一不可：**四台节点共用同一对 hbbs 密钥**、**不能在客户端配置自定义服务器**、**节点数据库不能不一致**。

## 2. 代码依据

| 环节 | 位置 | 作用 |
|---|---|---|
| 默认列表 | `libs/hbb_common/src/config.rs`，`RENDEZVOUS_SERVERS` | 现为 `id-hk / id-us / id-uk / id-kr .desk.1add2.com` 四台。`id-sg` 未加入（IP 待定）。 |
| 列表选择 | `libs/hbb_common/src/config.rs`，`Config::get_rendezvous_servers()` | 只有在没有 `EXE_RENDEZVOUS_SERVER`、`custom-rendezvous-server`、`PROD_RENDEZVOUS_SERVER`，且没有服务器下发的 `rendezvous-servers` 时，才返回内置列表。**设置了任何一项，列表会被压成一台。** |
| 并行注册 | `src/rendezvous_mediator.rs:354` 起 | `for host in servers` 逐台 `tokio::spawn`，每台各自注册，互不阻塞。 |
| 选最快 | `libs/hbb_common/src/config.rs`，`update_latency()` | 每台收到响应时记录 RTT，把延迟最小的那台写入 `CONFIG2.rendezvous_server`。写入点：`rendezvous_mediator.rs:439-461`（UDP）与 `:654-658`（TCP）。 |
| 控制端取用 | `src/common.rs` 的 `get_rendezvous_server()`；`Config::get_rendezvous_server()` | 优先取 `CONFIG2.rendezvous_server`，即上面的最快节点。 |
| 测速（启动时） | `src/common.rs:852` 的 `test_rendezvous_server_` | 只在 `stop-service=Y` 或手动刷新时运行一次。 |

**与 M0 报告的一处修正**：M0 §4 写“控制端测速选最快那台（`common.rs:852`）”。实际上，日常选路依据是**每次注册响应的 RTT**（`rendezvous_mediator.rs` + `update_latency`）；`common.rs:852` 只是启动时的一次性测速。结论不变，但依据位置应以本文为准。

## 3. 必须满足的条件

### 3.1 四台节点共用同一对 hbbs 密钥（硬性）

- 控制端校验对方身份时，用的是单一常量 `RS_PUB_KEY`（`client.rs:2928`，`secure_connection`）。
- hbbs 用自己的私钥签名 `(id, pk)`（`mf-server/src/rendezvous_server.rs:1367`）。
- 所以**四台 hbbs 必须使用同一个私钥文件**（`id_ed25519` 与对应的 `id_ed25519.pub`），否则某台签出的签名会校验失败。
- `RS_PUB_KEY` 目前仍为空，**不要编造**，等节点部署后用真实公钥填入。
- 私钥属于机密，只能通过安全渠道分发到四台机器，不进 Git。

### 3.2 不能在客户端填自定义服务器

填了 `custom-rendezvous-server`、`PROD_RENDEZVOUS_SERVER`（来自 `custom.txt` 或构建参数）或 Windows 授权文件里的服务器，列表会被压成一台，多 ID 并行失效。打包时要确认这些都是空的。

### 3.3 节点数据库要一致（风险）

- `rendezvous_mediator.rs:1331-1340` 的 `handle_uuid_mismatch` 在收到 `UUID_MISMATCH` 时会调用 `Config::update_id()`，**设备 ID 会被重新生成**。
- 多节点并行后，任何一台节点如果保存了同一 ID 的旧记录（例如某台重建数据库后误保留了旧数据），它返回的 `UUID_MISMATCH` 都会让设备换 ID。
- 对策：节点数据库只允许由 hbbs 自己写入，不手工改；重建节点时只拷贝密钥，不拷贝数据库。这一点需要 W1 在部署手册里写明，并在实测中验证。

## 4. 其他注意事项

- **中继由同一台 hbbs 选**：控制端请求经过哪台 hbbs，中继就由那台决定，被控端也会收到同一台给出的中继地址（它也注册在这台上）。因此每台 hbbs 应挂自己地域的 hbbr，中继列表由各自的 `-r` 参数决定。（待实测确认）
- **每台设备要维持 4 条长连接**，日常流量很小，但要注意服务器的连接数上限。
- **不能保证“同一设备在四台上的 ID 一致”**以外的状态一致：会话状态、在线表都只在各自内存里。路线 B 只解决“注册可用”，不解决状态共享。
- 只有 `RENDEZVOUS_SERVERS` 内的节点会被自动使用，`id-sg` 以后加入时要同时改这个常量并发新版本（或由服务器下发列表，但需要配合 `serial` 机制，本次未做）。

## 5. 实测清单（M0 待办 2）

1. 四台 hbbs 使用同一密钥，`RS_PUB_KEY` 填入公钥后，控制端能连上四台中的任一台并完成打洞。
2. 关掉最快的一台，控制端在 3 秒内切换到下一台（看 `update_latency` 的日志，`Update rendezvous_server in config`）。
3. 被控端同时在线于四台，`ONLINE` 状态四台都正常。
4. 在其中一台的数据库里人为制造 `UUID_MISMATCH`，确认设备 ID 是否会变化（预期会变，作为风险记录）。
5. 客户端不填任何自定义服务器，抓包确认只连接这四台 IP。

## 6. 结论的边界

- 本文只说明代码能走并行路径，**不代表性能、可用性已经验证**。
- 如果实测发现多台 hbbs 的打洞成功率明显低于单台，回退到路线 A（主备 + 浮动 IP）。
