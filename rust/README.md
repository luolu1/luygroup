# luygroup · Rust 重写

Python 版（`../app`）的 Rust 全量重写。目标：PostgreSQL 数据库、Telegram Bot（teloxide）、Web 控制台（axum + Leptos SSR）。

## 工作区结构

```
rust/
├── Cargo.toml            # workspace（core/db/bot/web/app）
├── migrations/           # PostgreSQL DDL（42 张表，源自 Python 模型）
└── crates/
    ├── core/             # 配置、错误、时间
    ├── db/               # PgPool、迁移、42 表 row 模型、核心查询
    ├── bot/              # teloxide handlers（P2 阶段）
    ├── web/              # axum + Leptos（P3 阶段）
    └── app/              # 二进制入口：组合 bot + web
```

阶段划分与模块映射见 [`MIGRATION.md`](MIGRATION.md)。

## 运行

需要 PostgreSQL 与一个 `config.json`（沿用 Python 版的结构，`bot.token` 必填）。

```sh
cd rust
export DATABASE_URL="postgres://luygroup:PASSWORD@127.0.0.1:5432/luygroup"
export GROUPGUARD_CONFIG=../config.json
export WEB_HOST=127.0.0.1 WEB_PORT=8091
cargo run -p lg-app
```

环境变量覆盖：

- `DATABASE_URL`：优先于 `database.url`
- `WEB_HOST` / `WEB_PORT`：覆盖 `web.host` / `web.port`
- `GROUPGUARD_CONFIG`：配置文件路径（默认 `../config.json`）

启动时会自动执行 `migrations/`（幂等），并输出：

- `GET /healthz` → `{"ok":true,"database":"ok"}`
- `GET /api/rust/status` → 服务阶段与数据库类型

## 测试

```sh
cargo check --workspace
cargo clippy --workspace
```

## 当前阶段

P0 骨架完成：workspace、PostgreSQL 连接与迁移、42 表模型、健康检查。Bot 与 Web 业务逻辑按 `MIGRATION.md` 的阶段继续实现。
