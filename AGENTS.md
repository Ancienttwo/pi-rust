# pi-rust 开发约定

本仓库是 `bigfish1913/pi-rust` 的 Fork，由 Officers 和 byok-sdk 以 RPC 子进程方式共用。分支、同步方式和与上游的差异见 [FORK.md](FORK.md)。

- 只放通用的 Agent 能力。金融 Skills、工作簿工具、设备管理和授权策略属于使用它的产品。
- 新增依赖必须通过 `cargo deny check licenses sources bans`。`deny.toml` 的许可证清单只有仓库所有者能放宽。
- 不加入账号登录。
- 不阅读、不引用 `Dicklesworthstone/pi_agent_rust` 的源码，它的许可证对使用者有额外限制。

提交前运行：

```bash
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
cargo deny check licenses sources bans
```
