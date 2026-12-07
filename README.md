# luygroup

Telegram 群组管理机器人 + Web 控制台。集封禁禁言、反广告、进群验证、警告系统、跨群联动、全局黑名单、AI 助理、积分商城与互动玩法于一体。

- 机器人：aiogram 3（长轮询）
- 控制台：FastAPI + Jinja2 服务端渲染
- 数据库：SQLite（SQLAlchemy 2 async，WAL 模式）
- 界面与文档：中文

---

## 目录

- [功能一览](#功能一览)
- [技术栈](#技术栈)
- [目录结构](#目录结构)
- [快速开始](#快速开始)
- [配置文件](#配置文件)
- [机器人权限](#机器人权限)
- [命令列表](#命令列表)
- [AI 功能](#ai-功能)
- [积分体系与玩法](#积分体系与玩法)
- [Web 控制台](#web-控制台)
- [角色、订阅与群组绑定](#角色订阅与群组绑定)
- [部署](#部署)
- [安全建议](#安全建议)
- [已知限制](#已知限制)
- [常见问题](#常见问题)

---

## 功能一览

### 群组安全

- 封禁 / 解封 / 移出 / 禁言 / 解除禁言
- 被封禁或移出的成员再次入群后自动保持禁言，直到管理员明确解除禁言
- 警告与警告记录，达到阈值自动禁言、踢出或封禁；记录显示处置时间、处置方式与可筛选的记录 ID，AI 误杀可直接复核并写入学习数据
- 删除违规消息（回复消息后执行）
- 反广告：内置正则、群组关键词（普通文本 / 正则）、允许域名、最大长度、转发消息拦截
- 关键词回复：命中关键词后发送预设回复，适合自动答疑；回复动作不会删除原消息
- 成员处置：在控制台「成员」与「反广告与警告」页直接禁言、解禁、封禁、解封或踢出；清除警告在「成员」页操作
- 反刷屏：时间窗口内消息频率限制，可配置触发动作
- 白名单 / 免检名单；Telegram 群管理员与机器人全局管理员自动免疫
- 管理日志：命令操作、验证、举报、抽奖、竞拍等事件记录
- 必关频道：进群时必须关注的频道，支持多个
- 进群验证：图片验证码（点击对应按钮）或外部网页图片滑块验证（点击按钮在浏览器打开，完成滑块后自动入群）、答错立即换图、累计答错 3 次移出、超时踢出、必须设置用户名、邀请链接核销
- 群组自动登记：机器人被拉入群组或收到消息时自动创建群组记录；也可在控制台手动添加
- 新人欢迎语：验证通过或直接进群后自动发送，支持 `{name}`、`{group}`、`{id}` 占位符
- 全局黑名单：进群自动拦截并封禁，全机器人共享
- 跨群封禁联动：共享联动群 / 自动匹配所有已开启跨群封禁的群组
- 举报与通报：成员回复消息举报，可转发给指定会话或其他订阅群

### AI 能力

- AI 广告检测：在本地规则未命中时抽样送审，降低漏判
- AI 管理助理：解释群规、整理信息、起草公告
- AI 闲聊：群内 @机器人 或 `/ask` 对话
- 三种能力可分别开关
- OpenAI 兼容接口，支持 `/chat/completions` 与 `/responses` 两种调用格式，文本模型与图像模型可各自独立选择调用格式，多个接口按优先级排序、失败自动切换备用
- 供应商模板：选择 OpenAI、DeepSeek、OpenRouter、硅基流动、Moonshot、智谱、Groq、Together、Mistral、Ollama 或自定义接口，自动填入地址并拉取供应商模型列表
- 接口列表模式：可随时切换接口的供应商、模型、优先级与启用状态
- AI 学习数据：成功的广告判断、成员举报、助理回答与闲聊按群组写入本地 JSONL，重复内容优先命中学习数据，节省 token；不会自动过期，存储目录可在控制台修改
- AI 误杀复核：在「警告」页查看 AI 判定记录与原文，标记「误杀并学习」后该消息会写入学习数据并按正常消息处理
- AI 接口添加页：接口列表页通过「添加供应商与模型」按钮进入独立添加页，避免设置页过长
- 每群每日 AI 请求额度与广告检测样本额度
- AI 调用记录、命中率、延迟与供应商统计

### 本地广告检测逻辑

本地检测不依赖 AI，顺序如下：

1. 只检查群组 / 超级群组中的文本或图片说明；纯图片、贴纸、文件不会做文字检测。
2. 跳过机器人、匿名管理员、`bot.admin_ids` 全局管理员、Telegram 群管理员和白名单成员。
3. 如果开启反刷屏，先检查时间窗口内的消息频率。
4. 如果开启反广告：
   - 先匹配群组自定义关键词（普通文本 / 正则，可设置删除、警告、禁言、踢出、封禁或关键词回复）；
   - 再匹配内置规则：外链、Telegram 链接、手机号、诱导私聊、博彩、币圈、色情、黑产、批发/代发、批量订单、自动下单、会员/账号售卖、中文商品交易、低价促销、合租/拼车、频道推广等；
   - 再检查允许域名、最大消息长度、是否禁止转发频道消息；
   - 最后检查短时间重复发送相同内容。
5. 命中后按规则动作处理：内置规则、刷屏、转发等默认先删除消息；关键词的删除/警告/禁言/踢出/封禁动作会删除原消息，关键词回复动作只发送预设回复，不删除原消息；警告达到阈值后按群设置禁言、踢出或封禁。
6. 只有本地规则没有命中时，才会在开启 `ai_ad_enabled` 且存在可用 AI 接口的情况下抽样送 AI 判断。没有配置或启用 AI 接口时，AI 检测不会生效，但本地规则仍然有效。

### 积分与互动

- 发言积分、冷却时间、每日签到
- 积分商城：商品、库存、积分价格、自定义奖励文案
- 积分红包：拼手气红包，过期自动退回
- 抽奖：群内管理员发起，私聊配置参与门槛、中奖人数和开奖条件，开奖后公布领奖联系人
- 竞拍：起拍价、加价幅度、出价自动冻结、被超过自动退款
- 管理员可在控制台手动增减成员积分

### Web 控制台

- 总览：群组、成员、消息、AI、举报等核心指标
- 群组列表与详情，14 个设置标签页
- AI 接口管理、连通性测试、用量与事件
- 全局黑名单管理
- 举报记录查看与删除
- 账户余额在线充值与订阅在线支付（易支付）
- 群组统计、AI 调用与命中分析
- 协助管理员与细粒度权限
- 全部页面中文，移动端自适应

---

## 技术栈

| 组件 | 版本 / 说明 |
| --- | --- |
| Python | 3.13 |
| aiogram | 3.31 |
| FastAPI | 0.146 |
| Starlette | 1.9 |
| SQLAlchemy | 2.x async |
| 数据库 | SQLite + aiosqlite |
| 模板 | Jinja2 |
| HTTP 客户端 | httpx |

---

## 目录结构

```text
groupguard/
├── app/
│   ├── main.py                 # 同进程启动：Bot + Web
│   ├── config.py               # 配置加载与路径解析
│   ├── db.py                   # 引擎、会话、建表、AI 接口种子
│   ├── models.py               # 全部数据表
│   ├── entitlements.py         # 角色、订阅、功能门禁与群组绑定
│   ├── bot/
│   │   ├── main.py             # Dispatcher、路由、Bot 启动
│   │   ├── captcha.py          # 进群验证图片验证码生成
│   │   ├── helpers.py          # 权限、目标解析、封禁/禁言等
│   │   ├── keyboards.py        # 按钮与命令面板
│   │   └── handlers/
│   │       ├── commands.py     # 通用命令、帮助、统计
│   │       ├── admin.py        # 管理命令与设置
│   │       ├── moderation.py   # 实时反广告、刷屏、AI 检测
│   │       ├── join.py         # 进群验证、欢迎、邀请
│   │       ├── report.py       # 举报与通报
│   │       ├── games.py        # 积分、商城、红包、抽奖、竞拍
│   │       └── ai_chat.py      # /ask 与 AI 对话
│   ├── services/
│   │   ├── repo.py             # 数据访问辅助
│   │   ├── detect.py           # 本地广告检测与频率限制
│   │   ├── ai.py               # OpenAI 兼容调用、供应商模板与备用切换
│   │   ├── ai_learning.py      # AI 学习数据（按用途/群组 JSONL，长期保存）
│   │   ├── quota.py            # 每群每日 AI 额度
│   │   └── scheduler.py        # 验证超时、开奖、竞拍结算、红包退款
│   └── web/
│       ├── main.py             # FastAPI 应用、会话、静态资源
│       ├── auth.py             # 面板登录与鉴权
│       ├── pages.py            # 全部页面路由
│       ├── utils.py            # 模板过滤器
│       ├── templates/          # Jinja2 模板（含 ai_add.html 独立添加页）
│       └── static/             # CSS / JS（含 ai.js 交互）
├── config.example.json         # 配置模板（占位符）
├── config.json                 # 实际配置（已被 .gitignore 忽略）
├── data/                       # SQLite 数据库
├── deploy/                     # systemd / Nginx 示例
├── scripts/smoke_web.py        # Web 面板冒烟测试
├── scripts/smoke_permissions.py # 角色、订阅与群组绑定回归测试
├── scripts/smoke_commands.py   # Bot 命令回归测试
├── scripts/smoke_captcha.py    # 进群验证码回归测试
├── scripts/smoke_scheduler_idempotency.py # 定时任务幂等性回归测试
├── scripts/smoke_rejoin_mute.py # 再次入群自动禁言回归测试
├── scripts/smoke_scheduler.py  # 验证超时移出回归测试
├── Dockerfile
├── docker-compose.yml
├── Makefile
├── run_bot.py                  # 只启动 Bot
├── run_web.py                  # 只启动 Web
└── requirements.txt
```

---

## 快速开始

### 1. 环境要求

- Python 3.13（推荐）
- 能访问 Telegram Bot API 的网络环境
- 一个从 [@BotFather](https://t.me/BotFather) 获取的 Bot Token
- 你的 Telegram 数字 ID（可先私聊机器人发送 `/id`）

### 2. 安装依赖

```bash
cd /opt/groupguard
python3.13 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
```

也可以直接使用 Makefile：

```bash
make install
```

### 3. 准备配置

```bash
cp config.example.json config.json
```

编辑 `config.json`，至少填写：

- `bot.token`：Bot Token
- `bot.admin_ids`：机器人全局管理员 Telegram ID 列表
- `web.secret_key`：会话签名密钥，必须改成随机长字符串
- `web.base_url`：控制台实际访问地址（例如 `https://gg.example.com`）

生成随机密钥：

```bash
python -c "import secrets; print(secrets.token_urlsafe(32))"
```

### 4. 启动

一键部署（默认 Docker Compose）：

```bash
sudo bash deploy/install.sh
```

选择部署方式：

```bash
sudo bash deploy/install.sh docker-compose
sudo bash deploy/install.sh docker
sudo bash deploy/install.sh systemd
```

脚本会创建 `data/`，仅在 `config.json` 不存在时从 `config.example.json` 复制配置；不会覆盖现有配置或数据库。首次部署后请填写 `config.json` 中的 `bot.token`、`bot.admin_ids` 和随机 `web.secret_key`，然后重新启动对应服务。

#### 方式一：Docker Compose（推荐）

```bash
docker compose up -d --build
docker compose ps
docker compose logs -f --tail=200
```

Compose 会启动两个服务：`groupguard-web` 监听 8090，`groupguard-bot` 运行 Telegram Bot。两个服务共享宿主机的 `config.json` 和 `data/`，容器异常退出会自动重启。停止时使用：

```bash
docker compose down
```

如需查看控制台健康状态：

```bash
curl http://127.0.0.1:8090/healthz
```

#### 方式二：Docker

不使用 Compose 时，使用一键脚本：

```bash
sudo bash deploy/install.sh docker
docker ps --filter name=groupguard-
docker logs -f groupguard-bot
```

该模式创建 `groupguard` Docker network，并分别启动 `groupguard-web` 与 `groupguard-bot`。停止服务：

```bash
docker rm -f groupguard-web groupguard-bot
```

#### 方式三：systemd

适用于使用 systemd 的 Linux 服务器：

```bash
sudo bash deploy/install.sh systemd
systemctl status groupguard-web groupguard-bot
journalctl -u groupguard-web -f
journalctl -u groupguard-bot -f
```

手动安装 systemd 单元时，复制 `deploy/groupguard-web.service` 和 `deploy/groupguard-bot.service` 到 `/etc/systemd/system/`，然后执行：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now groupguard-web groupguard-bot
```

停止或重启：

```bash
sudo systemctl stop groupguard-web groupguard-bot
sudo systemctl restart groupguard-web groupguard-bot
```

#### 本地开发启动

本地非 Docker 启动方式仍可使用同进程模式：

```bash
python -m app.main
```

或：

```bash
make run
```

只启动其中一个：

```bash
python run_bot.py    # 仅 Telegram Bot
python run_web.py    # 仅 Web 控制台
```

生产环境不要同时运行这些本地进程和 Compose 服务，否则会造成 8090 端口冲突，或让同一个 Bot Token 被多个进程轮询。

三种生产部署方式只能选择一种。迁移已有进程时，先启动目标部署并验证 `healthz`/Bot 日志，再停止旧的 `run_web.py` 与 `run_bot.py`；不要让两个部署同时运行同一个 Bot Token。

启动后：

- 控制台：`http://服务器地址:8090`
- 健康检查：`http://服务器地址:8090/healthz`
- 登录方式：Token 登录，不再使用面板密码
  - 首次启动且数据库中还没有对应账号时，`bot.admin_ids` 中的每个 Telegram ID 会自动创建为超管控制台账号；随后私聊机器人发送 `/token` 获取登录码；
  - 之后在 Telegram 私聊机器人发送 `/token`（`/console` 仍兼容），即可获取 15 分钟有效且只能使用一次的登录码；按钮地址形如 `{base_url}/console?token=...`，打开后直接登录；
  - `bot.admin_ids` 只用于自动创建超管账号，以及 Bot 端全局管理员判定（全局豁免、禁止对超管执行操作），它不是面板登录密码。

### 5. 首次使用

1. 把机器人拉进群，设为管理员。
2. 授予权限：删除消息、封禁用户、邀请用户（进群验证需要）。
3. 在群里发送 `/id` 获取群 ID；机器人进群或收到消息后会自动登记，也可在控制台「群组」页手动添加。
4. 打开群组详情，按标签页配置反广告、警告、验证、AI、积分等。
5. 发送 `/help` 查看命令面板。

---

## 配置文件

默认读取项目根目录的 `config.json`。可通过环境变量指定其他路径：

```bash
GROUPGUARD_CONFIG=/etc/groupguard/config.json python -m app.main
```

若相对路径不存在，程序会尝试从项目根目录查找，因此从其他目录启动也能正常工作。SQLite 相对路径以配置文件所在目录为基准。

### `bot`

| 字段 | 说明 |
| --- | --- |
| `token` | Telegram Bot Token，必填 |
| `admin_ids` | 全局管理员 Telegram 数字 ID 数组。拥有全部权限，管理全局黑名单；首次启动时会自动创建对应的超管控制台账号 |
| `username` | 机器人用户名（可选，留空自动获取） |
| `proxy` | HTTP/SOCKS 代理，例如 `http://127.0.0.1:7890`；留空不使用 |

### `web`

| 字段 | 说明 |
| --- | --- |
| `host` | 监听地址，容器内通常为 `0.0.0.0` |
| `port` | 监听端口，默认 `8090` |
| `secret_key` | 会话签名密钥，必须随机且保密 |
| `password`（旧版） | 已废弃。旧配置中的 `password` 键会被忽略，可安全删除；控制台只使用 Token 登录 |
| `base_url` | 控制台对外地址。以 `https://` 开头时会自动给会话 Cookie 加 `Secure` |
| `session_max_age` | 登录会话有效期（秒），默认 86400 |

### `database`

| 字段 | 说明 |
| --- | --- |
| `url` | SQLAlchemy 异步数据库 URL，默认 `sqlite+aiosqlite:///./data/groupguard.db` |

SQLite 已自动启用 WAL、`busy_timeout=5000` 与外键约束。单机场景无需额外数据库服务。

### `payments`

在线支付默认关闭。配置 `payments.enabled=true` 后，用户可以在「账户与订阅」页通过 Epay 为账户充值，也可以直接在线购买/续费 ¥8.00 月订阅。充值订单和支付订阅均由 Epay 异步通知确认；浏览器支付返回页不会直接发放余额或订阅。

推荐在控制台「支付渠道」页面维护渠道：超级管理员访问 `/payments`，点击「添加渠道」即可新增，支持图标、启用状态、排序权重、手续费与 Epay 商户参数。渠道按权重升序取第一个有效渠道下单，停用后不会参与选择。渠道删除不会删除已有订单记录，但存在待支付订单的渠道只能停用、不能删除。渠道保存后立即生效，无需重启。

渠道字段与结算规则：

| 字段 | 说明 |
| --- | --- |
| 渠道名称 | 管理标识，可重复展示在渠道列表 |
| 渠道图标 | PNG/JPG/WEBP/GIF，点击或拖拽上传，最大 512KB；可随时移除 |
| 渠道类型 | 当前仅支持 `epay` |
| 支付方式 | 展示给用户的支付方式，如 `alipay`/`wxpay`/`qqpay`/`bank`/`usdt`；需与 Epay 商户已开通类型一致 |
| 交互方式 | 二维码或跳转，仅作为渠道配置记录 |
| 排序权重 | 数值越小越靠前，相同权重按渠道 ID 升序 |
| 手续费 | 百分比（0~100）与固定金额（元）；两者都计入用户实付金额，余额入账金额仍为订单原值 |
| 启用 | 停用后用户端不可选该渠道 |
| 版本 | `V1` 走 `submit.php` 跳转收银台；`V2` 走 `mapi.php` 接口下单 |
| 支付网关 | Epay 站点根地址，例如 `https://pay.example.com`，不要附加接口路径 |
| 商户 ID / 商户密钥 | Epay 商户 PID 与密钥；密钥仅保存在数据库，编辑时留空表示不修改 |
| 通知地址 / 同步地址 | 留空时分别使用 `{web.base_url}/payments/epay/notify` 与 `{web.base_url}/account/recharge/return` |
| 结算货币 | 例如 `CNY` |
| 汇率基数 | 可选，例如 `7.2` 表示按该汇率折算实付金额；留空不转换 |

订单入账金额只以本地订单为准：回调金额必须与订单记录的实付金额一致，签名、商户 ID、订单号与交易号都要匹配才会结算，重复回调不会重复入账。

`config.json` 中的 `payments.epay` 作为旧版兼容配置：只有当数据库中从未创建过支付渠道时才使用；一旦创建过渠道，即使全部停用也不会再回退到旧配置，避免用户下单到未维护的商户。

```json
{
  "payments": {
    "enabled": true,
    "provider": "epay",
    "min_amount_cents": 100,
    "max_amount_cents": 100000,
    "epay": {
      "base_url": "https://pay.example.com",
      "pid": "商户ID",
      "key": "商户密钥",
      "type": "alipay",
      "method": "",
      "timeout": 15
    }
  }
}
```

- `base_url` 填 Epay 网站根地址，不要附加 `/mapi.php`；下单使用标准 `mapi.php` 接口。
- `pid` 和 `key` 使用 Epay 商户配置。`type` 必须是该 Epay 实例实际启用的支付类型；留空时由 Epay 收银台选择。
- `method` 通常留空，只有 Epay 商户端明确要求时才设置。
- 金额上下限以整数分配置；示例为 ¥1.00 至 ¥1000.00。
- 在 Epay 商户后台登记异步通知地址：`{web.base_url}/payments/epay/notify`。`web.base_url` 必须是公网可访问的 HTTPS 地址。
- 使用独立且保密的商户密钥；不要把真实配置提交到 Git。当前适配器使用 Epay V2 传统 MD5 商户签名模式，不支持 Epay RSA 商户模式；订单回调重复到达不会重复入账。
- `return_url` 仅用于用户返回账户页。支付结果以签名通过的异步通知为准。

Epay 配置修改后重启 Web 服务以加载配置：`docker compose up -d --build`；若使用 systemd 则重启 `groupguard-web`。

### `defaults`

新建群组时采用的默认值。之后可在控制台按群修改，不会影响已有群组。

| 字段 | 默认 | 说明 |
| --- | --- | --- |
| `warn_limit` | 3 | 警告阈值，`0` 表示不自动处罚 |
| `warn_action` | mute | 达到阈值后的动作：`mute` / `kick` / `ban` |
| `mute_minutes` | 60 | 默认禁言时长 |
| `flood_limit` | 8 | 时间窗口内最大消息数 |
| `flood_window` | 10 | 刷屏统计窗口（秒） |
| `flood_action` | mute | 刷屏触发动作 |
| `ai_daily_quota` | 200 | 每群每日 AI 请求额度，`0` 为不限 |
| `sample_daily_quota` | 500 | 每群每日 AI 广告检测样本额度，`0` 为不限 |
| `points_per_message` | 1 | 每条消息获得的积分 |
| `points_cooldown` | 60 | 发言积分冷却（秒） |
| `daily_bonus` | 5 | 每日签到奖励 |
| `verification_mode` | image | 入群验证方式：`image`（图片验证码，默认）、`webapp`（外部网页图片滑块验证，点击按钮在浏览器打开）、`hybrid`（两者并存） |
| `verification_webapp_url` | "" | 外部验证页 HTTPS 地址，如 `https://verify.example.com/verify`；verification_mode 为 webapp/hybrid 时必填，且须对 Telegram 用户浏览器直接可访问 |

### `ai`

| 字段 | 说明 |
| --- | --- |
| `timeout` | 单次接口超时（秒） |
| `max_context_messages` | 对话上下文保留条数 |
| `learning_dir` | AI 学习数据根目录；内部自动使用 `ad_detection`、`assistant`、`chat` 三个子目录。相对路径按项目目录解析，可在控制台修改并自动迁移已有 JSONL |
| `providers` | 首次启动时写入数据库的 AI 接口种子 |

接口对象字段：

| 字段 | 说明 |
| --- | --- |
| `name` | 唯一名称，如 `primary`、`backup` |
| `label` | 显示名称 |
| `base_url` | OpenAI 兼容地址，如 `https://api.openai.com/v1`；也可直接填完整的 `/chat/completions` 或 `/responses` |
| `api_key` | 接口密钥，可留空（本地模型） |
| `model` | 模型名，如 `gpt-4o-mini`、`deepseek-chat` |
| `api_mode` | 文本模型调用格式：`chat`（默认，`/chat/completions`）或 `responses`（`/responses`） |
| `vision_model` | 图像模型名，留空表示不启用图像识别 |
| `vision_api_mode` | 图像模型调用格式：`chat`（默认）或 `responses`，可与 `api_mode` 不同 |
| `priority` | 优先级，数值越小越优先 |
| `enabled` | 是否启用 |
| `builtin` | 是否为内置接口标记 |

> 配置中的 `providers` 只在数据库中不存在同名接口时写入。之后以数据库为准，优先在控制台「AI 接口」页面修改，避免配置与数据库不一致。

---

## 机器人权限

将机器人设为群管理员，并至少授予：

- 删除消息
- 封禁用户
- 邀请用户（进群验证、邀请链接需要）
- 限制成员（禁言需要）

若使用「必关频道」，还需要把机器人加入对应频道并设为管理员，否则无法查询成员是否已关注。

> Telegram Bot API 限制：机器人无法读取用户简介（bio），因此「简介检测」只能对姓名和用户名做关键词近似匹配。

---

## 命令列表

Telegram 命令面板按聊天类型分别注册：私聊只显示私聊命令，群组只显示群组命令。输入 `/ads`（群组）或 `/start`（私聊）可随时打开对应菜单。

### 私聊命令

| 命令 | 说明 |
| --- | --- |
| `/start` | 快速开始并自动建立控制台账号 |
| `/console` | 获取订阅控制台登录地址（仅私聊，群内不公开） |
| `/sub` | 查看当前套餐、到期时间、绑定群组与有效功能 |
| `/unbanme` | 自助解除机器人自动执行的封禁 |
| `/unmuteme` | 自助解除机器人自动执行的禁言 |
| `/cjtz` | 开启/关闭抽奖私聊推送，可带 `on` / `off` |
| `/jptz` | 开启/关闭竞拍私聊推送，可带 `on` / `off` |

> `/unbanme` 与 `/unmuteme` 不会覆盖管理员手动封禁/禁言，也不会绕过全局黑名单或入群自动禁言。控制台地址与 Token 只在私聊显示。

### 群组命令

| 命令 | 说明 |
| --- | --- |
| `/ads` | 总菜单 |
| `/ban` | 回复广告消息封禁（也支持 `@用户名` / 用户 ID） |
| `/iunban` | 全局解封并尝试跨群解除限制 |
| `/jy 用户ID 10m` | 手动禁言；支持 `10`、`10m`、`1h`、`2d` 及中文单位 |
| `/jcjy` | 解除禁言（回复被禁言用户） |
| `/wladd` | 回复用户添加白名单 |
| `/wlrm` | 回复用户移除白名单 |
| `/fy` | 查询某人的近 10 天、近 30 天和累计发言 |
| `/cf` | 查询封禁历史、处置原因和当前限制状态 |
| `/jf` | 查看自己的积分与排名 |
| `/id` | 查询用户 ID、群 ID |
| `/cj` | 群内管理员发起，随后在机器人私聊中发送 `标题 \| 奖品 [参与费] [分钟]` 并确认 |
| `/jp 物品 \| 起拍价 [加价幅度] [分钟]` | 发起竞拍 |

### 兼容命令与高级命令

以下命令仍可使用，但不会出现在 Telegram 命令面板中：

- 控制台旧别名：`/panel`、`/token`、`/subscription`。
- 群组旧别名：`/mute`、`/unmute`、`/whitelist`、`/unwhitelist`、`/points`、`/lottery`、`/auction` 等。
- 群组管理扩展：`/unban`、`/kick`、`/warn`、`/unwarn`、`/resetwarns`、`/del`、`/addkeyword`、`/addreply`、`/keywords`、`/delkeyword`、`/logs`、`/settings`。
- 设置：`/setrules`、`/setwarn`、`/setflood`、`/setmute`、`/setwelcome`、`/setverify`、`/setai`、`/setquota`、`/setcrossban`、`/setreport`。
- 进群与邀请：`/verify`、`/invite`、`/invites`。
- 频道、联动与协助管理：`/channels`、`/addchannel`、`/delchannel`、`/assistant`、`/crosslink`、`/reportlink`、`/gblacklist`。
- 积分与玩法扩展：`/checkin`、`/shop`、`/buy`、`/redpacket`、`/bid`。

> 抽奖、竞拍、红包的时间在机器人消息中按**北京时间**显示；数据库与控制台存储/显示 UTC 时间。

## AI 功能

### 三种能力

| 能力 | 开关字段 | 行为 |
| --- | --- | --- |
| 广告检测 | `ai_ad_enabled` | 本地规则未命中时，将消息送 AI 判断；命中按警告处理 |
| 管理助理 | `ai_assistant_enabled` | 群内 @机器人 或 `/ask` 时，以助理身份回答，可带入群规 |
| 闲聊 | `ai_chat_enabled` | 未开启助理但开启闲聊时，以轻松语气对话 |

优先级：@机器人 时若开启管理助理则使用助理，否则使用闲聊。`/ask` 同理。

### 接口优先级与备用

- 所有启用的接口按 `priority` 升序尝试，数值越小越优先；
- 遇到网络错误、HTTP 4xx/5xx、空响应时自动尝试下一个；
- 广告检测在接口拒绝 `response_format` 时会自动去掉 JSON 模式重试一次；
- 控制台「AI 接口」页以列表模式展示所有接口，卡片头部集中放置「测试文本」「测试图像」、删除、编辑、优先级徽标与启用开关；测试按钮会按各自模型配置的调用格式与模型名发起请求；
- 列表页点击「添加供应商与模型」进入独立添加页，避免把列表页拉得过长；
- 添加接口时先选择供应商模板，面板会自动填入接口地址，并可通过「获取供应商模型」拉取 `/models` 列表；接口地址缺少协议时会自动补全（公网默认 `https://`，本机与内网地址默认 `http://`）；
- 每个接口卡片直接提供供应商下拉框和模型下拉框：供应商变更后立即保存；点击模型下拉框时会先调用 `/ai/models` 拉取该接口的全部模型，再在列表中切换，样式与供应商下拉框一致；也可直接在搜索框中输入自定义模型名后按回车应用，下拉菜单底部提供「重新获取」；拉取期间显示加载状态。
- 文本模型与图像模型各自拥有独立的「接口类型」下拉框，可分别设为 Chat Completions 或 Responses；两者共用同一个接口地址与 API Key，适合文本与图像走不同供应商格式的场景。

兼容任意 OpenAI 风格接口，支持 `/chat/completions` 与 `/responses` 两种格式。文本模型与图像模型可以分别指定调用格式，例如文本模型走 `/responses`、图像模型走 `/chat/completions`。可在控制台「文本模型接口类型」与「图像模型接口类型」中分别切换。例如：

```text
https://api.openai.com/v1
https://api.deepseek.com/v1
https://openrouter.ai/api/v1
https://api.siliconflow.cn/v1
http://127.0.0.1:11434/v1
```

### AI 学习数据

学习数据用于减少重复内容消耗的 token，同时作为机器人的长期训练数据，默认位于 `data/ai_learning/`。广告检测、管理助理和闲聊分开存放，互不混用：

```text
data/ai_learning/
├── ad_detection/          # AI 广告检测
│   ├── group_<群ID>.jsonl
│   └── global.jsonl
├── assistant/             # AI 管理助理
│   ├── group_<群ID>.jsonl
│   └── global.jsonl
└── chat/                  # AI 闲聊
    ├── group_<群ID>.jsonl
    └── global.jsonl
```

- 每个用途、每个群组各一个 `group_<群ID>.jsonl` 文件，私聊与全局数据写入对应目录的 `global.jsonl`；
- 同一用途、同一群组内按规范化后的文本精确匹配，大小写与多余空白不影响命中；
- **长期保存，不自动过期**：广告判断、管理助理回答、闲聊数据都会一直保留；
- 仅保存成功的 AI 结果，调用失败不会写入；
- 控制台「AI 接口」页显示已学习条目、命中次数和三个分类目录，可修改存储根目录；更换目录时会自动迁移三个子目录中的 JSONL 文件；
- 旧版本直接放在 `data/ai_learning/*.jsonl` 的文件会在启动或首次读取时按 `kind` 自动拆分到对应子目录，合并时按缓存键去重；写入失败时保留原文件，不会丢数据；
- 成员举报提交后会先以待审核广告样本记录；管理员在「举报」页确认或驳回后会覆盖为广告或正常消息标签。
- 控制台不提供清空入口。需要删除时请在服务器上操作对应子目录，且不会影响机器人运行。

> 学习数据用于性能优化和历史训练，不是强制规则来源。管理员在「警告」页将 AI 判定标记为误杀后，会覆盖对应广告判断并把该消息记为正常消息；标记「确认违规」会恢复警告并写回广告判定。

### 每群每日额度

| 额度 | 说明 |
| --- | --- |
| `ai_daily_quota` | 每日 AI 请求数。助理、闲聊、广告检测都消耗；一次请求失败切换到备用接口时会按尝试次数计费 |
| `sample_daily_quota` | 每日广告检测抽样数。只统计送审消息，用于控制审核成本 |

额度按 UTC 自然日重置，`0` 表示不限制。额度用完后：

- 广告检测跳过，本地规则仍然生效；
- 助理/闲聊回复额度提示。

控制台的「AI」和「统计」页面可查看请求数、样本数、命中数与接口延迟。

---

## 积分体系与玩法

### 获取积分

- 发言奖励：每条消息获得 `points_per_message`，受 `points_cooldown` 冷却限制；
- 每日签到：`/checkin` 获得 `daily_bonus`；
- 管理员在控制台群组详情「积分」标签中手动增减。

### 积分商城

在控制台「积分玩法」标签添加商品：名称、价格、库存、奖励类型与奖励文案。成员用 `/shop` 查看、`/buy 编号` 或点击按钮购买。库存为 0 时不可购买。

### 积分红包

`/redpacket 总额 个数 [备注]`，先到先得，每人限领一次。24 小时未领完自动过期，剩余积分退回发送者。

### 抽奖

群内管理员发送 `/cj` 后，机器人第一条私聊会标明抽奖目标群组，然后按步骤分别询问标题、奖品、参与条件、中奖人数、开奖条件和领奖联系人。开奖时间使用绝对日期时间，格式为 `YYYY-MM-DD HH:MM`，按北京时间（UTC+8）解释。配置过程中可以点击“返回上一步”修改；发起后 5 分钟内未确认创建，草稿会自动撤销。参与条件可选无门槛、发送指定关键词、达到最低积分或累计发言数；开奖也可选达到指定参与人数。符合条件的成员仍需点击群内按钮报名。达到开奖条件后机器人随机抽取指定数量的中奖者并公布领奖联系人；无人参与则流奖。

关键词抽奖中，成员在群内发送匹配关键词后会自动报名，无需再点参与按钮。创建者可私聊使用 `/cjhistory` 查看自己的抽奖与已记录中奖者，使用 `/cjcancel 编号` 取消尚未达到开奖条件的抽奖。

标题和奖品会分别询问，例如先发送标题：

```text
周末抽奖
```

随后单独发送奖品：

```text
一个月会员
```

### 竞拍

```text
/jp 稀有头像框 | 100 10 30
```

管理员通过私聊与机器人的交互式向导创建竞拍，配置项包括：

- 拍品名称和描述
- 竞拍类型（积分竞拍 / 货币竞拍）
- 起拍价和加价幅度
- 持续时间
- 延时规则（出价后至少保留的分钟数）
- **落锤间隔**（1-60 分钟，默认 1 分钟）

成员用 `/bid 金额` 或 `/bid 编号 金额` 出价；出价时扣除积分，被更高价超过后自动退回。

**落锤提醒机制**：
- 系统在截止前 `间隔×2` 和 `间隔×1` 分钟发送两次提醒
- 只有在最后 `间隔×2` 分钟内的出价才会延时截止时间
- 示例：
  - `间隔=1分钟`：提醒在截止前 2 分钟和 1 分钟，延时窗口为最后 2 分钟
  - `间隔=2分钟`：提醒在截止前 4 分钟和 2 分钟，延时窗口为最后 4 分钟
  - `间隔=3分钟`：提醒在截止前 6 分钟和 3 分钟，延时窗口为最后 6 分钟

到期最高价成交。旧别名命令 `/auction` 仍可使用。

---

## Web 控制台

登录流程（仅支持 Token）：

1. 首次启动时，`bot.admin_ids` 中的 Telegram ID 若还没有控制台账号，会自动创建为超管账号；随后私聊机器人发送 `/token` 获取登录码。
2. 之后在 Telegram 私聊机器人发送 `/token`，每次都会重新签发一个 15 分钟登录码；`/console`、`/panel` 仍兼容。
3. 打开 `{base_url}/console?token=...` 后，服务端直接兑换登录码，成功后写入名为 `groupguard_session` 的会话 Cookie 并跳转到控制台。登录码只能使用一次，也可以访问 `/login` 直接粘贴登录码。
4. 会话有效期由 `web.session_max_age` 控制（默认 86400 秒），与登录码有效期独立；每次请求都会由 `ConsoleContextMiddleware` 从数据库重建权限，因此停用账号或取消订阅会立即生效。
5. 登录码过期、被使用、被超管在「用户」页重置，或账号被停用时，原地址立即失效；重新私聊 `/token` 获取新地址即可。
6. 点击页面右上角「退出」按钮（POST `/logout`）可清除会话；直接 GET 访问 `/logout` 会返回 405。

页面说明：

| 页面 | 内容 |
| --- | --- |
| 总览 | 群组、成员、消息、AI、举报等汇总与近期动态 |
| 群组 | 搜索群组、手动添加群组、进入详情 |
| 群组详情 | 基础设置、反广告与警告、AI、进群验证、协助管理、成员、警告、关键词、白名单、必关频道、联动与通报、积分玩法、管理日志、举报，共 14 个标签；成员与违规记录页可直接对账号执行禁言/解禁/封禁/解封/踢出，清警告在成员页操作；警告页显示处置时间与处置方式，支持按记录 ID、成员、处置、来源和 AI 审核状态筛选，并可对 AI 判定标记误杀并学习 |
| AI 接口 | 供应商模板、独立添加页、拉取模型、接口列表增删改、模型切换、学习数据统计与存储目录设置、优先级、启用状态、连通性测试、14 天用量与事件 |
| 黑名单 | 全局黑名单增删 |
| 通报 | 举报记录查看与删除 |
| 统计 | 群组日统计、AI 调用与命中分析 |

群组设置采用分片保存：每个标签只提交自己的字段，不会清空其他标签的配置。

群组记录会在机器人被拉入群组、或收到群内消息时自动创建。若列表中没有目标群组，也可在「群组」页输入群组 ID 或 `@群用户名` 手动添加；添加时会通过 `getChatMember` 校验机器人是否真的在群内，不在群内会拒绝添加。群详情页顶部会显示机器人当前状态，包括是否在群、是否管理员、是否具备封禁/限制成员权限。页面上的「邀请机器人入群」按钮使用 `config.json` 的 `bot.username` 生成入群链接。

「成员」页只显示机器人记录过的人（进群、发言、验证或被执行过管理操作）。Telegram Bot API 没有“列出群内全部成员”的接口，机器人无法自动拉取完整成员名单；页面会同时显示 Telegram 群当前人数。点击「同步成员状态」可刷新已知成员的在群/封禁状态，并补录群管理员。需要查看已离开或被封禁的成员时，勾选「含已离开」。

---

## 角色、订阅与群组绑定

控制台账号与 Telegram 身份解耦，权限由「角色 + 订阅套餐 + 群组绑定」共同决定。

### 角色

| 角色 | 能力 |
| --- | --- |
| `superadmin`（超级管理员） | 全部功能、全部群组、群组数量不限；可访问 `/users` 管理其他账号。`bot.admin_ids` 只在首次建库时把对应 Telegram ID 自动创建为超管。 |
| `subscriber`（订阅用户） | 全部高级功能；可绑定群数、AI 请求与样本额度由当前套餐决定。 |
| `user`（普通用户） | 仅基础功能：反广告/刷屏/警告、成员与警告查询、关键词、白名单、必关频道、基础进群验证、日志等；默认最多绑定 2 个群组，不包含 AI、跨群联动、全局黑名单、举报通报、积分玩法、协助管理员、全量统计等高级功能。 |

存在生效中的订阅时，账号也会获得高级权限（`role=subscriber` 或有效 `Subscription` 二者满足其一即可），角色与订阅始终以数据库最新状态为准。

### 套餐与额度

`subscription_plans` 表定义套餐：`name`、`label`、`group_limit`（可绑定群数）、`ai_daily_quota`（每群每日 AI 请求）、`sample_daily_quota`（每群每日广告检测样本）、`features`、`enabled`。

首次建库会写入默认 `pro`（订阅版）套餐：

| 字段 | 默认值 |
| --- | --- |
| `group_limit` | 5 |
| `ai_daily_quota` | 200 次/天 |
| `sample_daily_quota` | 500 次/天 |

订阅记录（`subscriptions`）包含用户、套餐、状态、开始与到期时间；到期或取消后自动回落到基础权限。超管可在 `/users` 页为用户开通或取消订阅，并选择套餐与有效天数。

群详情中设置的每群 AI 额度仍可单独调整，但实际生效值不会超过账号套餐上限；`0` 表示该群不单独限制。

### 群组绑定

- 在控制台「群组」页添加群组，或由某用户把机器人拉入群组时，会自动建立该用户的 `ConsoleGroupAccess` 绑定（role=`owner`）；该用户可在群内使用 `/ban` 等管理命令，控制台也会显示群组所属用户。
- 普通用户最多绑定 2 个群组，订阅用户最多绑定 5 个群组；超管不限。达到上限时需先升级订阅或解绑。
- 一个群只能绑定一个控制台用户；尝试添加已被其他用户绑定的群会被拒绝。
- 群详情、成员操作、设置、AI、积分等页面与接口都按绑定隔离，未绑定的群对非超管返回 404。
- 超管可查看和操作全部群组，不需要绑定。

### 未绑定群组的兼容规则

由机器人直接登记、且没有任何控制台用户绑定的群（platform-managed）继续放行全部功能，不受普通用户权限限制。该规则由 `entitlements.group_feature_allowed()` 实现，用于兼容旧部署与平台自管群。

### 超管「用户」页面

仅 `superadmin` 可访问 `/users`，可搜索账号并：

- 修改角色（`user` / `subscriber`，超管角色不可在此修改）；
- 开通或取消订阅、选择套餐与有效天数；
- 启用/停用账号（停用后会话与 Bot 侧权限立即失效，超管不可停用）；
- 重新签发一次性登录码，页面会直接显示新的 15 分钟 `/console?token=...` 登录地址。

用户列表为「用户、订阅（含到期时间）、绑定群组数量、状态、操作」五列；列表头部会显示当前结果中的绑定群组总数，便于判断账号是否接近配额。

余额与 AI 用量：

- 编辑弹窗中可修改账号余额（单位元，最多两位小数）；超管账号不在控制台维护余额，输入非法时保持原值并提示。
- 已登录用户可在页面顶部栏看到自己的可用余额。
- 订阅用户在「AI 接口」页可看到「今日 AI 用量」与「近 14 天接口调用」：前者按自己绑定的群组汇总今日请求、抽样与命中，并与套餐每日请求额度对比；后者按接口统计已记录的 AI 事件与命中数。
- 非超级管理员的「AI 学习数据」卡片不再显示「分类目录」与「分类」，只保留已学习条目与累计命中。

订阅购买与续费（余额扣款）：所有非超级管理员可在「账户与订阅」页面用账户余额自助购买或续费。价格固定为 **8 CNY / 一个日历月**；余额以人民币 CNY 计价（内部按整数分存储）。未到期续费从当前到期时间顺延，已过期时从购买时刻起算一个月；余额不足时既不扣款也不改动订阅。超级管理员无需购买订阅。Bot 的 `/sub` 会显示账户余额并提示在控制台「账户与订阅」中购买。

### 两套门禁如何协同

Web 端用 `Entitlements.can()` 控制页面与操作，Bot 端用 `group_feature_allowed()` 按群的绑定账号判定；两者读取同一份角色、订阅与绑定数据，因此权限变更会同时生效。

---

## 部署

### 方式一：systemd 同进程（推荐）

同进程运行 Bot 与控制台，共享一个事件循环和数据库连接，部署最简单。

```bash
sudo useradd --system --home /opt/groupguard --shell /usr/sbin/nologin groupguard
sudo chown -R groupguard:groupguard /opt/groupguard
sudo cp deploy/groupguard.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now groupguard
sudo systemctl status groupguard
```

查看日志：

```bash
journalctl -u groupguard -f
```

### 方式二：systemd 分离部署

Bot 与 Web 分成两个服务，适合需要单独重启控制台的场景：

```bash
sudo cp deploy/groupguard-bot.service deploy/groupguard-web.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now groupguard-web groupguard-bot
```

> 两个进程会同时访问同一个 SQLite 数据库。项目已启用 WAL 与 busy timeout，通常没有问题；但首次建表建议先启动 Web 再启动 Bot，或直接使用同进程模式。

### 方式三：Docker Compose

```bash
cp .env.example .env
# 准备好 config.json
docker compose up -d --build
docker compose logs -f
```

说明：

- `./config.json` 以只读方式挂载到容器 `/app/config.json`；
- `./data` 挂载到 `/app/data`，数据库持久化；
- 默认映射 `8090:8090`，可用 `.env` 中的 `WEB_PORT` 修改宿主机端口；
- 容器内运行 `python -m app.main`，Bot 与控制台同进程。

停止与更新：

```bash
docker compose down
docker compose up -d --build
```

### 数据库迁移

应用启动时会自动执行增量的表结构升级（只新增缺失字段与索引，不删除数据），因此一般升级只需重新构建并重启服务：

```bash
docker compose up -d --build
```

`deploy/install.sh` 也会在启动前调用同一套升级逻辑，补齐旧数据库缺失的字段。若需手动检查或迁移已有数据库，可执行：

```bash
sudo -u groupguard PYTHONPATH=/opt/groupguard \
  python3 -c "from sqlalchemy import create_engine; from app.db import _upgrade_sqlite_schema; e = create_engine('sqlite:////opt/groupguard/data/groupguard.db'); c = e.begin(); conn = c.__enter__(); _upgrade_sqlite_schema(conn); c.__exit__(None, None, None); e.dispose()"
```

升级前建议先复制一份 `data/groupguard.db` 备份。

### Nginx + HTTPS 反向代理

参考 `deploy/nginx.conf.example`。要点：

- 将域名反向代理到 `127.0.0.1:8090`；
- 传递 `Host`、`X-Forwarded-For`、`X-Forwarded-Proto`；
- 将 `config.json` 的 `web.base_url` 改为 `https://你的域名`，会话 Cookie 会自动启用 `Secure`；
- 建议只开放 80/443，8090 仅监听本机或通过防火墙限制。

---

## 安全建议

- **不要提交 `config.json`**：其中包含 Bot Token、会话密钥和控制台 Token 等敏感信息。项目已将其加入 `.gitignore`。
- 使用强随机 `web.secret_key`，不要沿用示例值。
- 控制台 Token 等同于登录凭据：不要转发、截图或写入日志；怀疑泄露时请超管在「用户」页重置 Token 与登录路径，或在私聊重新 `/console` 生成新地址。
- 控制台登录码只保存哈希，且成功使用后立即失效；确认页禁止缓存并清除地址栏中的登录码。仍应限制数据库与 `data/` 目录权限（例如仅服务账号可读，`chmod 600 data/groupguard.db`）。
- 尽量通过 HTTPS 访问控制台；`web.base_url` 使用 `https://` 时会话 Cookie 自动启用 `Secure`。
- 控制台写操作（POST/PUT/PATCH/DELETE）会校验 `Origin`/`Referer` 与请求 `Host` 或 `web.base_url` 一致，不一致返回 403；反向代理必须保留正确的 `Host` 头，或把 `web.base_url` 配成浏览器实际访问的外部地址，否则所有表单提交都会被拒绝。
- 退出登录使用 POST 表单（页面右上角「退出」），避免被第三方页面用 GET 链接触发强制登出。
- `bot.admin_ids` 只填写可信账号；全局管理员可以操作所有群组和全局黑名单。
- 不要把 8090 端口直接暴露到公网；使用 Nginx/Caddy 反向代理并配置防火墙。
- 定期备份 `data/groupguard.db`（以及 WAL 文件）。备份前可先停止服务，或使用 SQLite 在线备份命令。
- 若 Bot Token 泄露，立即在 @BotFather 中撤销并重新生成。
- AI 接口密钥保存在数据库中，请限制数据库文件权限。

---

## 已知限制

- **无法读取用户简介**：Telegram Bot API 不提供 bio，简介检测只能检查姓名与用户名。
- **抽奖/竞拍/红包没有资金托管**：奖品由管理员线下发放，机器人只记录结果。
- **AI 可能误判**：广告检测结果仅作为辅助，重要群组建议保留人工复核；可在控制台查看 AI 事件。
- **反刷屏与重复检测为进程内内存状态**：重启后清空；多进程部署时各进程独立统计。
- **时间显示**：机器人消息中显示北京时间（东八区），数据库和控制台存储/显示 UTC 时间。
- **SQLite 单机限制**：适合中小型群组；大规模多实例部署建议改用 PostgreSQL 并调整数据库驱动。
- **必关频道依赖机器人权限**：机器人必须是频道管理员，否则无法查询成员关注状态。
- **外部验证页需公网 HTTPS**：开启 `webapp`/`hybrid` 验证模式后，`verification_webapp_url` 必须是对 Telegram 用户浏览器直接可访问的 HTTPS 地址，用户点击「点击验证」后在内置浏览器打开并完成图片滑块。若控制台前面套了 Cloudflare 等带托管挑战的代理，需确保挑战不拦截验证页，否则用户无法打开；此时请保留图片验证码模式或改用不带挑战的 HTTPS 域名。此验证页不依赖 Telegram 小程序，无需在 @BotFather 注册 WebApp 域。

---

## 常见问题

**机器人没有反应？**

1. 检查 Token 是否正确、服务器能否访问 `api.telegram.org`；
2. 确认机器人已被拉进群并设为管理员；
3. 查看 `journalctl -u groupguard -f` 或容器日志；
4. 私聊机器人发送 `/ping`。

**控制台登录失败？**

- 登录码已过期或已使用：在 Telegram 私聊机器人重新发送 `/token` 获取新地址；
- 账号被超管停用：联系超级管理员恢复；停用后原 Token 与登录路径立即失效；
- `bot.admin_ids` 只在账号不存在时自动创建超管账号，之后修改 `admin_ids` 不会重置或找回已有账号的 Token；
- 清除浏览器中的 `groupguard_session` Cookie 后重试，或点击右上角「退出」按钮（POST `/logout`）再登录；
- 检查 `base_url` 是否与浏览器实际访问地址一致；使用 HTTPS 时确认反向代理已正确传递协议，否则 `Secure` Cookie 可能无法写入。

**群组没有出现在控制台？**

机器人需要在群里收到过消息或成员变动事件。把机器人拉进群后发送一条消息，或让成员进群触发事件。

**AI 一直不可用？**

- 在「AI 接口」页确认至少有一个接口已启用；
- 检查 `base_url` 是否包含正确的 `/v1` 路径；
- 使用「测试」按钮验证连通性；
- 确认该群当日额度未用完（`0` 表示不限）。

**验证码答错后怎么办？**

每个验证码只能尝试一次，答错会立即更换新验证码；同一轮验证中累计答错 3 次会被移出群组。更换验证码不会重置 5 分钟验证时限。

**被封禁或移出的成员重新入群后为什么不能说话？**

这是预期的保护行为。成员被管理员封禁、移出，或因警告达到上限被踢出后，再次入群会自动禁言，即使通过了进群验证也不会自动解除。管理员可在群组「成员」页点击「解禁」恢复其发言权限。

**验证超时后成员被踢出？**

这是预期行为。可在群组「进群验证」中调整超时时间，或关闭验证。超时时间最小 60 秒。验证超时移出不会触发“再次入群自动禁言”，用户重新入群后可正常完成验证。

如果机器人缺少「封禁用户」权限，超时移出会失败：群内会提示管理员手动处理，控制台会记录 `verify_timeout_kick_failed`。修正机器人权限后，让用户重新进群即可重新验证。

**如何备份数据？**

```bash
sqlite3 data/groupguard.db ".backup 'backup-$(date +%F).db'"
```

或直接备份整个 `data/` 目录（建议停服）。

---

## 许可

本项目为私有部署项目，未附带开源许可证。使用前请确认符合你的实际需求与所在地法律法规。
