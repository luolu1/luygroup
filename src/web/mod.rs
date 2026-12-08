use std::sync::Arc;
use axum::routing::{get, post};
use axum::{Router, Json, extract::{State, Query}, response::{Html, Redirect}};
use axum::response::IntoResponse;
use serde::Deserialize;
use sha2::Digest;
use crate::config::Config;
use crate::db::DbPool;
use crate::models::{Group, Verification, Member};

pub async fn run(cfg: Arc<Config>, pool: DbPool) -> anyhow::Result<()> {
    let port = cfg.web.port;
    let app = build_router(cfg, pool)?;
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("groupguard-rs web on {}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

pub fn build_router(cfg: Arc<Config>, pool: DbPool) -> anyhow::Result<Router> {
    let state = (cfg, pool);
    Ok(Router::new()
        .route("/healthz", get(healthz))
        .route("/login", get(login_page))
        .route("/login", post(login_post))
        .route("/groups", get(groups_page))
        .route("/groups/{id}", get(group_detail))
        .route("/groups/{id}/settings", post(save_settings))
        .route("/groups/{id}/channels/add", post(add_channel))
        .route("/groups/{id}/channels/{entry_id}/delete", post(delete_channel))
        .route("/groups/{id}/delete", post(delete_group))
        .route("/verify", get(verify_page))
        .route("/api/webapp/puzzle", get(puzzle_api))
        .route("/api/webapp/verify", get(verify_api))
        .with_state(state))
}

async fn healthz() -> Json<serde_json::Value> {
    Json(serde_json::json!({"ok": true}))
}

async fn login_page() -> Html<&'static str> {
    Html("<!DOCTYPE html><html><head><meta charset='utf-8'><title>luygroup 登录</title><style>body{font-family:sans-serif;display:flex;justify-content:center;align-items:center;height:100vh;background:#1a1d23;color:#eee}form{background:#22262e;padding:40px;border-radius:12px}input{width:100%;padding:12px;margin:8px 0;border-radius:8px;border:1px solid #444;background:#1a1d23;color:#eee;box-sizing:border-box}button{width:100%;padding:12px;background:#4f8ef7;color:#fff;border:none;border-radius:8px;cursor:pointer;margin-top:16px}</style></head><body><form method='post' action='/login'><h2>🛡 luygroup 控制台</h2><input name='token' placeholder='输入控制台登录码' required><button type='submit'>登录</button></form></body></html>")
}

#[derive(Deserialize)]
struct LoginForm { token: String }

async fn login_post(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    axum::Form(form): axum::Form<LoginForm>,
) -> Redirect {
        let hash = hex::encode(sha2::Sha256::digest(form.token.as_bytes()));
    if let Ok(Some(user)) = sqlx::query_as::<_, crate::models::ConsoleUser>(
        "SELECT * FROM console_users WHERE token_hash = ?",
    ).bind(&hash).fetch_optional(&pool).await {
        if user.is_active {
            return Redirect::to("/groups");
        }
    }
    Redirect::to("/login?err=1")
}

async fn groups_page(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
) -> Html<String> {
    let groups: Vec<Group> = sqlx::query_as(
        "SELECT * FROM groups WHERE chat_type IN ('group','supergroup') AND is_active = 1 ORDER BY updated_at DESC LIMIT 300",
    ).fetch_all(&pool).await.unwrap_or_default();

    let mut rows = String::new();
    for g in &groups {
        rows.push_str(&format!(
            "<tr><td><a href='/groups/{0}'>{1}</a><div class='faint mono small'>{0}</div></td>\
             <td class='num'>{2}</td><td class='num'>{3}</td><td>{4}</td>\
             <td class='nowrap'><a class='btn' href='/groups/{0}'>设置</a> \
             <form method='post' action='/groups/{0}/delete' style='display:inline'>\
             <button class='btn danger'>删除</button></form></td></tr>",
            g.id, g.title, g.member_count, g.message_count,
            if g.verify_enabled { "验证" } else { "" },
        ));
    }
    let tpl = std::fs::read_to_string("templates/groups.html").unwrap_or_default();
    Html(tpl.replace("{rows}", &rows))
}

async fn group_detail(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Html<String> {
    let group = Group::by_id(&pool, id).await.ok().flatten();
    match group {
        Some(g) => {
            let channels: Vec<crate::models::RequiredChannel> = sqlx::query_as(
                "SELECT * FROM required_channels WHERE group_id = ?",
            ).bind(id).fetch_all(&pool).await.unwrap_or_default();
            let mut ch_rows = String::new();
            for c in &channels {
                ch_rows.push_str(&format!(
                    "<tr><td>{0} <div class='faint mono small'>{1}</div></td><td class='small'>{2}</td>\
                     <td><form method='post' action='/groups/{3}/channels/{4}/delete'><button class='btn'>删除</button></form></td></tr>",
                    if c.title.is_empty() { format!("频道 {}", c.channel_id) } else { c.title.clone() },
                    c.channel_id,
                    if c.invite_link.is_empty() { "—".to_string() } else { format!("<a href='{}'>链接</a>", c.invite_link) },
                    id, c.id,
                ));
            }
            let tpl = std::fs::read_to_string("templates/group_detail.html").unwrap_or_default();
            Html(tpl
                .replace("{rows}", &ch_rows)
                .replace("{title}", &g.title)
                .replace("{group_id}", &g.id.to_string())
                .replace("{id}", &id.to_string()))
        }
        None => Html("<h1>群组不存在</h1>".into()),
    }
}

#[derive(serde::Deserialize)]
struct SettingsForm {
    #[serde(default)]
    _scope: Option<String>,
    #[serde(default)]
    verify_enabled: Option<String>,
    #[serde(default)]
    verification_mode: Option<String>,
    #[serde(default)]
    anti_ad_enabled: Option<String>,
}

async fn save_settings(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    axum::Form(form): axum::Form<SettingsForm>,
) -> Redirect {
    let scope = form._scope.unwrap_or_else(|| "general".into());
    match scope.as_str() {
        "join" => {
            sqlx::query("UPDATE groups SET verify_enabled = ?, verification_mode = ? WHERE id = ?")
                .bind(form.verify_enabled.is_some())
                .bind(form.verification_mode.unwrap_or_else(|| "image".into()))
                .bind(id)
                .execute(&pool).await.ok();
        }
        "moderation" => {
            sqlx::query("UPDATE groups SET anti_ad_enabled = ? WHERE id = ?")
                .bind(form.anti_ad_enabled.is_some())
                .bind(id)
                .execute(&pool).await.ok();
        }
        _ => {}
    }
    Redirect::to(&format!("/groups/{}?msg=saved", id))
}

#[derive(serde::Deserialize)]
struct ChannelForm {
    channel_id: i64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    invite_link: Option<String>,
}

async fn add_channel(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    axum::Form(form): axum::Form<ChannelForm>,
) -> Redirect {
    sqlx::query(
        "INSERT INTO required_channels (group_id, channel_id, title, username, invite_link) \
         VALUES (?, ?, ?, ?, ?) ON CONFLICT(group_id, channel_id) DO UPDATE SET \
         title = excluded.title, username = excluded.username, invite_link = excluded.invite_link",
    )
    .bind(id)
    .bind(form.channel_id)
    .bind(form.title.unwrap_or_default())
    .bind(form.username.unwrap_or_default())
    .bind(form.invite_link.unwrap_or_default())
    .execute(&pool).await.ok();
    Redirect::to(&format!("/groups/{}?msg=channel_saved", id))
}

async fn delete_channel(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    axum::extract::Path((id, entry)): axum::extract::Path<(i64, i32)>,
) -> Redirect {
    sqlx::query("DELETE FROM required_channels WHERE id = ? AND group_id = ?")
        .bind(entry).bind(id)
        .execute(&pool).await.ok();
    Redirect::to(&format!("/groups/{}", id))
}

async fn delete_group(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Redirect {
    let tables = [
        "member_daily_stats", "members", "warnings", "whitelist", "keywords", "keyword_hits",
        "admins", "admin_logs", "ai_usage", "ai_events", "verifications", "required_channels",
        "invite_codes", "cross_links", "report_links", "reports", "points_transactions",
        "daily_checkins", "shop_items", "shop_orders", "red_packets", "lotteries",
        "group_daily_stats", "pending_actions", "auctions", "console_group_access",
    ];
    for t in tables {
        let _ = sqlx::query(&format!("DELETE FROM {} WHERE group_id = ?", t))
            .bind(id).execute(&pool).await;
    }
    let _ = sqlx::query("DELETE FROM red_packet_claims WHERE red_packet_id IN (SELECT id FROM red_packets WHERE group_id = ?)")
        .bind(id).execute(&pool).await;
    let _ = sqlx::query("DELETE FROM lottery_entries WHERE lottery_id IN (SELECT id FROM lotteries WHERE group_id = ?)")
        .bind(id).execute(&pool).await;
    let _ = sqlx::query("DELETE FROM lottery_winners WHERE lottery_id IN (SELECT id FROM lotteries WHERE group_id = ?)")
        .bind(id).execute(&pool).await;
    let _ = sqlx::query("DELETE FROM auction_bids WHERE auction_id IN (SELECT id FROM auctions WHERE group_id = ?)")
        .bind(id).execute(&pool).await;
    sqlx::query("DELETE FROM groups WHERE id = ?").bind(id).execute(&pool).await.ok();
    Redirect::to("/groups?msg=deleted")
}

async fn verify_page() -> Html<&'static str> {
    Html(include_str!("../../static/webapp/verify.html"))
}

#[derive(Deserialize)]
struct PuzzleQuery { token: String }

async fn puzzle_api(
    State((_cfg, pool)): State<(Arc<Config>, DbPool)>,
    Query(q): Query<PuzzleQuery>,
) -> impl axum::response::IntoResponse {
    let v = Verification::by_token(&pool, &q.token).await.ok().flatten();
    match v {
        Some(v) if v.status == "pending" => {
            let (img, _) = crate::bot::captcha::render_slider_puzzle(&q.token);
            axum::response::Response::builder()
                .header("content-type", "image/png")
                .body(axum::body::Body::from(img))
                .unwrap()
        }
        _ => axum::http::StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
struct VerifyQuery { token: String, offset: i32 }

async fn verify_api(
    State((cfg, pool)): State<(Arc<Config>, DbPool)>,
    Query(q): Query<VerifyQuery>,
) -> Json<serde_json::Value> {
    let v = Verification::by_token(&pool, &q.token).await.ok().flatten();
    let Some(v) = v else {
        return Json(serde_json::json!({"ok": false, "detail": "验证会话不存在或已失效"}));
    };
    if v.status != "pending" {
        return Json(serde_json::json!({"ok": false, "detail": "该验证已处理"}));
    }
    let gap_x = v.webapp_gap_x.unwrap_or(-1);
    if (q.offset - gap_x).abs() > 24 {
        sqlx::query("UPDATE verifications SET failed_attempts = COALESCE(failed_attempts, 0) + 1 WHERE id = ?")
            .bind(v.id).execute(&pool).await.ok();
        return Json(serde_json::json!({"ok": false, "detail": "滑块位置未对齐缺口，请重新拖动"}));
    }

    let now = crate::db::utcnow_naive();
    sqlx::query("UPDATE verifications SET status = 'passed', passed_at = ? WHERE id = ?")
        .bind(now).bind(v.id).execute(&pool).await.ok();
    let _ = Member::ensure(&pool, v.group_id, v.user_id, "", "").await;
    sqlx::query("UPDATE members SET is_verified = 1, verification_restricted = 0 WHERE group_id = ? AND user_id = ?")
        .bind(v.group_id).bind(v.user_id).execute(&pool).await.ok();

    let token = cfg.bot.token.clone();
    let base = format!("https://api.telegram.org/bot{}", token);
    let perms = serde_json::json!({
        "can_send_messages": true, "can_send_audios": true, "can_send_documents": true,
        "can_send_photos": true, "can_send_videos": true, "can_send_video_notes": true,
        "can_send_voice_notes": true, "can_send_polls": true, "can_send_other_messages": true,
        "can_add_web_page_previews": true, "can_react_to_messages": true,
    });
    let client = reqwest::Client::new();
    let _ = client.post(format!("{}/restrictChatMember", base))
        .json(&serde_json::json!({"chat_id": v.group_id, "user_id": v.user_id, "permissions": perms}))
        .send().await;
    let _ = client.post(format!("{}/sendMessage", base))
        .json(&serde_json::json!({
            "chat_id": v.group_id,
            "text": format!("<a href='tg://user?id={}'>{}</a> 完成滑块验证，欢迎加入！", v.user_id, v.user_id),
            "parse_mode": "HTML",
        }))
        .send().await;
    if let (Some(chat), Some(mid)) = (v.message_chat_id, v.message_id) {
        let _ = client.post(format!("{}/deleteMessage", base))
            .json(&serde_json::json!({"chat_id": chat, "message_id": mid}))
            .send().await;
    }
    Json(serde_json::json!({"ok": true}))
}
