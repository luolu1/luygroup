# luygroup 迁移到 Rust：范围与阶段清单

本文件记录 Python → Rust 全量重写的盘点范围、模块映射与阶段划分，作为后续实现的基准。

## 运行入口（Python 现状）

| 入口 | 作用 |
| --- | --- |
| `run_bot.py` | 仅启动 Telegram Bot（aiogram 长轮询） |
| `run_web.py` | 仅启动 FastAPI 控制台（uvicorn，默认 :8090） |
| `app/main.py` | 同进程启动 Bot + Web |

生产部署：`docker compose` 两个服务（`groupguard-bot`、`groupguard-web`），共享 `config.json` 与 `data/`（SQLite）。

## 模块盘点（Python 行数）

| Python 模块 | 行数 | Rust 目标 crate/module |
| --- | --- | --- |
| `app/bot/handlers/join.py` | 1233 | `bot::join`（进群验证、必关频道、欢迎） |
| `app/bot/handlers/admin.py` | 1344 | `bot::admin`（管理命令、频道、设置） |
| `app/bot/handlers/commands.py` | 1021 | `bot::commands`（菜单、/id、/console、转发识别） |
| `app/bot/handlers/games_auction.py` | 914 | `bot::games::auction` |
| `app/bot/handlers/games_lottery.py` | 724 | `bot::games::lottery` |
| `app/bot/handlers/games_shared.py` | 572 | `bot::games::shared` |
| `app/bot/handlers/moderation.py` | 496 | `bot::moderation`（反广告、刷屏、AI 检测） |
| `app/bot/handlers/games_points.py` | 268 | `bot::games::points` |
| `app/bot/handlers/games_redpacket.py` | 175 | `bot::games::redpacket` |
| `app/bot/handlers/report.py` | 165 | `bot::report` |
| `app/bot/handlers/ai_chat.py` | 131 | `bot::ai_chat` |
| `app/services/ai.py` | 1074 | `core::ai`（OpenAI 兼容、chat/responses 双模式） |
| `app/services/scheduler.py` | 703 | `app::scheduler`（超时验证、开奖、竞拍结算、红包退款） |
| `app/services/ai_learning.py` | 369 | `core::ai_learning`（JSONL 学习数据） |
| `app/services/repo.py` | 366 | `db::repo` |
| `app/services/detect.py` | 303 | `core::detect`（本地广告规则） |
| `app/services/auction_reminders.py` | 210 | `core::auction` |
| `app/services/quota.py` | 190 | `db::quota` |
| `app/services/lottery_rules.py` | 114 | `core::lottery` |
| `app/web/pages.py` | 2398 | `web::pages`（Jinja2 → Leptos SSR） |
| `app/web/pages_ai.py` / `pages_admin.py` / `pages_auth.py` | — | `web::pages_*` |
| `app/web/main.py` | 143 | `web::server`（axum 中间件、CSRF、会话） |
| `app/entitlements.py` | 395 | `core::entitlements`（角色/订阅/群绑定门禁） |
| `app/models.py` | 846 | `db::models`（42 张表） |
| `app/config.py` | 226 | `core::config`（Pydantic → serde） |
| `app/db.py` | 481 | `db::pool` + `migrations` |

## 数据表（42 张，PostgreSQL 目标）

`account_ledger_entries, admin_logs, admins, ai_events, ai_providers, ai_usage,
auction_bids, auction_reminders, auctions, console_group_access, console_users,
cross_links, daily_checkins, global_blacklist, group_daily_stats, groups,
invite_codes, keyword_hits, keywords, lotteries, lottery_entries,
lottery_qualifications, lottery_winners, member_daily_stats, members,
payment_channels, payment_orders, pending_actions, points_transactions,
red_packet_claims, red_packets, report_links, reports, required_channels,
shop_items, shop_orders, subscription_plans, subscriptions,
user_notification_preferences, verifications, warnings, whitelist`

DDL 来源：由 Python SQLAlchemy 模型编译为 PostgreSQL DDL（`migrations/0001_init.sql`），保证字段/索引/唯一约束一致。

## 阶段划分

| 阶段 | 内容 | 验收 |
| --- | --- | --- |
| P0 骨架 | workspace、配置、PG 连接、migrations、健康检查 | `cargo check` + `/healthz` 返回数据库 ok |
| P1 数据层 | 42 表模型、核心查询（群组/成员/验证/警告/频道） | 单元测试读写 PG |
| P2 Bot 核心 | teloxide 长轮询、进群验证、必关频道、反广告、命令 | 与 Python 行为一致的离线测试 |
| P3 Web 控制台 | axum + Leptos SSR：登录、群组、设置、AI 接口 | 页面可渲染、表单可保存 |
| P4 玩法 | 积分、商城、红包、抽奖、竞拍 | 状态机测试 |
| P5 支付/订阅 | Epay 下单与回调、订阅购买 | 签名与幂等校验 |
| P6 迁移切换 | SQLite → PG 数据导入、双跑对照、切流 | 关键行为 + 数据一致性校验 |

## 数据兼容与切换

- PostgreSQL 结构由现有模型生成，字段与索引一一对应。
- 旧 SQLite 数据通过一次性导入脚本写入 PG（显式赋值所有列）。
- 切换前 Python 服务与 Rust 服务不共用写库；Rust 在 PG 上独立验证，确认后一次性切换。
- 生产入口仍为 8090；Bot 使用同一 Bot Token，切换时先停 Python 轮询再启 Rust，避免双轮询。

## 前端方案

- 采用 Leptos（SSR，axum 集成）替换 Jinja2 模板；现有页面结构与中文文案保留。
- 首批实现登录、群组列表/详情、验证与频道设置，其余页面按阶段补齐。

## 实施进度（截至当前）

| 阶段 | 状态 | 提交 | 验证 |
| --- | --- | --- | --- |
| P0 骨架 | ✅ | 4ee98c1 | `/healthz` → `{"ok":true,"database":"ok"}`，PG 42 表建成 |
| P1 数据层 | ✅ | a40f70f | 42 表 row 模型 + 核心 repo；PG 集成测试通过 |
| P6 数据迁移 | ✅ | 6970ce8 | SQLite→PG 2682 行；42 表行数与 groups 内容一致 |
| P2 Bot | ✅ 核心 | a3d9b83,fe02d21,6b18b30,a625764,d31cb27 | 验证码、入群验证、超时踢出、必关频道、反广告、管理命令、欢迎语 |
| P3 Web | ✅ 核心 | 41c4c28,b6b60f7,535ea0f | 登录/会话 cookie、群组列表/详情、反广告设置、验证记录/警告/成员；登录 e2e 通过 |
| P4 积分 | ✅ 核心 | 5f9f836 | 积分/签到/商城；单元+集成测试 |
| P5 支付 | ✅ 核心 | 9234221 | Epay 签名/回调/订单结算幂等；单元+集成测试 |
| P4 玩法其余 | ⏳ 待做 | - | 红包、抽奖、竞拍状态机 |
| P6 切换 | ⏳ 待做 | - | 双跑对照、切流（需停 Python 轮询再开 RUN_BOT） |

已实现命令：`/id` `/start` `/verify` `/ban` `/mute [分钟]` `/unmute` `/warn` `/jf` `/checkin` `/shop` `/buy`。
Web 路由：`/login` `/logout` `/groups` `/groups/{id}` `/groups/{id}/settings|verifications|warnings|members` `/payments/epay/notify` `/healthz` `/api/rust/status`。

### 运行

```sh
cd rust
export DATABASE_URL=postgres://luygroup:PASSWORD@127.0.0.1:5432/luygroup
export GROUPGUARD_CONFIG=../config.json
export WEB_HOST=127.0.0.1 WEB_PORT=18095
# 仅 Web：
cargo run -p lg-app
# 同时跑 Bot（必须先停掉 Python 轮询，避免双轮询同一 token）：
RUN_BOT=1 cargo run -p lg-app
```

### 测试

```sh
DATABASE_URL=postgres://... cargo test --workspace
# lg-core: captcha/session/detect/payment 单元测试
# lg-db:   group/member/verification/channel/stat + 订单结算集成测试
```

## 实施进度（最终更新）

| 阶段 | 状态 |
| --- | --- |
| P0 骨架 | ✅ 4ee98c1 |
| P1 数据层 | ✅ a40f70f |
| P2 Bot（验证/超时踢出/必关频道/反广告/管理命令/欢迎语） | ✅ a3d9b83..d31cb27 |
| P3 Web（登录/群组/设置/验证记录/警告/成员） | ✅ 41c4c28..535ea0f |
| P4 积分/签到/商城 | ✅ 5f9f836 |
| P4 红包 | ✅ a9796d4 |
| P4 抽奖 | ✅ 5e96897 |
| P4 竞拍 | ✅ aba9996 |
| P5 支付（Epay 签名/回调/结算） | ✅ 9234221 |
| P6 数据迁移（2682 行、42 表校验） | ✅ 6970ce8 |
| P6 切流 | ⏳ 生产操作：停 Python 轮询 → RUN_BOT=1 启动 Rust → 观察日志 → 切 Nginx/Docker |

### 全部命令（Rust Bot）

`/id` `/start` `/verify` `/ban` `/mute [分钟]` `/unmute` `/warn`
`/jf` `/checkin` `/shop` `/buy 编号` `/redpacket 总额 个数 [备注]`
`/cj 标题|奖品|人数 [联系人]` `/cjdraw 编号`
`/jp 物品|起拍价|加价幅度|分钟` `/bid 编号 金额` `/finish 编号`

### 全部 Web 路由（Rust）

`/login` `/logout` `/groups` `/groups/{id}`（设置+必关频道）
`/groups/{id}/settings` `/groups/{id}/verifications|warnings|members`
`/payments/epay/notify` `/healthz` `/api/rust/status`

### 测试结果

`cargo test --workspace`（需 DATABASE_URL）：lg-core 16/16（captcha/session/detect/payment）、lg-db 5/5（群组/验证/频道/统计、订单结算、红包、抽奖、竞拍）。

## 切流运行手册（P6）

一键切换与回滚脚本已就绪（`rust/deploy/`），**由管理员在生产机执行**：

```sh
# 0) 构建 release 二进制（已完成则跳过）
cd /opt/luygroup/rust && cargo build --release -p lg-app

# 1) 切流（备份 SQLite → 同步最新数据到 PG → 停 Python → 启 Rust → 健康检查）
export DATABASE_URL="postgres://luygroup:PASSWORD@127.0.0.1:5432/luygroup"
bash rust/deploy/cutover.sh

# 2) 出问题立即回滚（停 Rust → 重启 Python Docker）
bash rust/deploy/rollback.sh
```

脚本行为：
- `cutover.sh`：缺 `DATABASE_URL`/二进制/SQLite 时拒绝执行；先备份 `data/groupguard.db`，再重放 SQLite→PG 迁移（捕获上次同步后的增量），停止 `groupguard-bot`/`groupguard-web` 两个容器，以 `RUN_BOT=1` 启动 Rust（Bot + Web 同进程，PID 写入 `data/rust-luygroup.pid`），最后对 `/healthz` 做最长 25 秒探测；失败打印日志尾并提示回滚命令。
- `rollback.sh`：停 Rust 进程、`docker compose up -d` 恢复 Python，确认 8090 健康。
- 双跑验证已完成：release 二进制（10MB）与 Python Docker 同时在线（18096 vs 8090），群组数据一致。

注意事项：
- 切流瞬间 Bot 会短暂离线（秒级）。
- 切流后 Python 不再写 SQLite，Rust 写 PostgreSQL；回滚会用 SQLite 数据（回滚前的 Rust 写入会留在 PG，不回写 SQLite）。

## 切流已完成（生产）

- 执行时间：2026-12-10（UTC），由 `rust/deploy/cutover.sh` 完成：备份 SQLite → 增量同步 2692 行到 PostgreSQL → 停 Python 容器 → 启 Rust。
- 运行方式：**systemd 服务 `luygroup-rust`**（`/etc/systemd/system/luygroup-rust.service`，EnvironmentFile `/etc/luygroup-rust.env`，`Restart=always`，已 `enable` 开机自启）。二进制 `/opt/luygroup/rust/target/release/luygroup`，监听 0.0.0.0:8090，`RUN_BOT=1`。
- 验证：`/healthz` → `{"ok":true,"database":"ok"}`；Bot 轮询已启用；`/console?token=` 自动登录正常；PG 数据完整（groups 5、vps 群成员 23）；`systemctl restart` 后自动恢复。
- 运维命令：
  - 状态：`systemctl status luygroup-rust`
  - 重启：`systemctl restart luygroup-rust`
  - 日志：`journalctl -u luygroup-rust -f` 或 `tail -f data/rust-luygroup.log`
  - 回滚 Python：`bash rust/deploy/rollback.sh`（会先 `systemctl stop/disable luygroup-rust`，再 `docker compose up -d`）
- 注意：Python 版已停止；其 SQLite 仅作备份。Rust 写 PostgreSQL。回滚会回到切流时同步的 SQLite 快照，切流后新写入的 PG 数据不会回写（已备份 SQLite 于 `data/optimization-backups/groupguard-pre-rust-*.db`）。
