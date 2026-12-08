# luygroup-rs

luygroup（Telegram 群组管理机器人 + Web 控制台）的 Rust 重写版。

## 技术栈

| 组件 | 说明 |
| --- | --- |
| teloxide 0.14 | Telegram Bot（对应 aiogram） |
| axum 0.8 | Web 控制台（对应 FastAPI） |
| sqlx 0.8 (SQLite) | 数据库（共享 Python 版同一个 groupguard.db） |
| image 0.25 | 验证码/滑块谜题图片生成（对应 Pillow） |
| reqwest 0.12 | Telegram Bot API / HTTP 客户端 |

## 当前覆盖的功能（第一批）

- **Bot 端**：入群事件监听、入群验证（图片验证码 + 外部滑块 + 必关频道按钮）、
  验证码回调处理（含错误次数累计）、本地反广告（内置关键词 + 群自定义关键词 + 白名单 + 管理员豁免）、
  消息统计、群组/频道自动登记。
- **Web 端**：/healthz、Token 登录、群组列表（含删除按钮）、群组详情（验证设置 + 必关频道管理 + 反广告开关）、
  群组级联删除（26 张直接表 + 间接表）、滑块验证页 /verify、谜题图 API、滑块提交 API（服务端直接解除限制 + 发欢迎语）。
- **数据库**：与 Python 版共享 SQLite 库，42 张表 schema 对齐，启动时自动补缺列（幂等迁移）。

## 待迁移（第二批）

积分/商城/红包/抽奖/竞拍、AI 检测（chat/responses 双模式）、Epay 支付与订阅权限、
定时任务（验证超时/开奖/红包退款/竞拍结算）、控制台完整 14 标签页、警告/成员管理页。

## 运行

```bash
cargo build --release
GROUPGUARD_CONFIG=/path/to/config.json GROUPGUARD_MODE=web ./target/release/groupguard
GROUPGUARD_MODE=bot   # 只跑 Bot
GROUPGUARD_MODE=all   # Bot + Web（默认）
```

## Docker

```bash
docker build -t groupguard-rs:latest .
```
