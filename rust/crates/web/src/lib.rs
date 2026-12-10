//! Web control panel: token login, session cookie, groups list and settings.
#![deny(unsafe_code)]

use axum::{
    Form, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use lg_core::session;
use lg_db::{PgPool, repo};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::query_as;

const SESSION_COOKIE: &str = "groupguard_session";
const SESSION_TTL: i64 = 86_400;

#[derive(Clone)]
pub struct WebState {
    pub pool: PgPool,
    pub secret: String,
    pub epay_pid: String,
    pub epay_key: String,
}

pub struct AuthedAdmin {
    pub console_user_id: i32,
    pub telegram_id: i64,
    pub is_superadmin: bool,
}

fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for pair in raw.split(';') {
        let mut parts = pair.trim().splitn(2, '=');
        if parts.next() == Some(name) {
            return parts.next().map(str::to_owned);
        }
    }
    None
}

async fn authed(state: &WebState, headers: &HeaderMap) -> Option<AuthedAdmin> {
    let token = cookie_value(headers, SESSION_COOKIE)?;
    let admin_id = session::verify(&state.secret, &token)?;
    let row = query_as::<_, (i32, i64, Option<String>)>(
        "SELECT id, telegram_id, role FROM console_users \
         WHERE telegram_id = $1 AND is_active = TRUE",
    )
    .bind(admin_id)
    .fetch_optional(&state.pool)
    .await
    .ok()??;
    let is_superadmin = row.2.as_deref() == Some("superadmin");
    Some(AuthedAdmin { console_user_id: row.0, telegram_id: row.1, is_superadmin })
}

async fn login_page() -> Html<&'static str> {
    Html(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>登录 · luygroup</title></head><body>\
         <h1>luygroup 控制台</h1>\
         <p>请先在 Telegram 私聊机器人发送 /token 获取一次性登录码。</p>\
         <form method=\"post\" action=\"/login\">\
         <input name=\"token\" placeholder=\"粘贴登录码\" required>\
         <button type=\"submit\">登录</button>\
         </form></body></html>",
    )
}

#[derive(Debug, Deserialize)]
struct LoginPayload {
    token: String,
}

async fn finish_login(state: &WebState, telegram_id: i64) -> Response {
    let session_token = session::sign(&state.secret, telegram_id, SESSION_TTL);
    let _ = sqlx::query("UPDATE console_users SET token_hash = '' WHERE telegram_id = $1")
        .bind(telegram_id)
        .execute(&state.pool)
        .await;
    let body = "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"refresh\" content=\"0;url=/groups\">\
         </head><body><a href=\"/groups\">继续</a></body></html>";
    let mut response = Html(body).into_response();
    if let Ok(value) = format!(
        "{SESSION_COOKIE}={session_token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_TTL}"
    )
    .parse::<axum::http::HeaderValue>()
    {
        response.headers_mut().insert(axum::http::header::SET_COOKIE, value);
    }
    response
}

async fn exchange_token(state: &WebState, raw: &str) -> Option<i64> {
    let token_hash = sha256_hex(raw.trim());
    let row = query_as::<_, (i64,)>(
        "SELECT telegram_id FROM console_users \
         WHERE token_hash = $1 AND is_active = TRUE \
           AND (token_expires_at IS NULL OR token_expires_at > NOW())",
    )
    .bind(&token_hash)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten()?;
    Some(row.0)
}

async fn login_submit(
    State(state): State<WebState>,
    Form(payload): Form<LoginPayload>,
) -> Response {
    match exchange_token(&state, &payload.token).await {
        Some(telegram_id) => finish_login(&state, telegram_id).await,
        None => Redirect::to("/login?err=invalid").into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct TokenQuery {
    token: String,
}

async fn console_login(
    State(state): State<WebState>,
    Query(query): Query<TokenQuery>,
) -> Response {
    match exchange_token(&state, &query.token).await {
        Some(telegram_id) => finish_login(&state, telegram_id).await,
        None => Redirect::to("/login?err=invalid").into_response(),
    }
}

async fn logout() -> Response {
    let mut response = Redirect::to("/login").into_response();
    if let Ok(value) = format!(
        "{SESSION_COOKIE}=deleted; Path=/; HttpOnly; SameSite=Lax; Max-Age=0"
    )
    .parse::<axum::http::HeaderValue>()
    {
        response.headers_mut().insert(axum::http::header::SET_COOKIE, value);
    }
    response
}

async fn require_admin(state: &WebState, headers: &HeaderMap) -> Result<AuthedAdmin, Response> {
    authed(state, headers).await.ok_or_else(|| Redirect::to("/login").into_response())
}

async fn groups_page(
    State(state): State<WebState>,
    headers: HeaderMap,
) -> Response {
    let _admin = match require_admin(&state, &headers).await {
        Ok(admin) => admin,
        Err(response) => return response,
    };
    let rows = query_as::<_, (i64, String)>(
        "SELECT id, COALESCE(title, '') FROM groups \
         WHERE chat_type IN ('group','supergroup') ORDER BY updated_at DESC NULLS LAST, id DESC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let items = rows
        .into_iter()
        .map(|(id, title)| format!("<li><a href=\"/groups/{id}\">{title}</a> <span class=\"faint\">({id})</span></li>"))
        .collect::<Vec<_>>()
        .join("");
    Html(format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>群组 · luygroup</title></head><body>\
         <h1>群组</h1><ul class=\"groups\">{items}</ul>\
         <form method=\"post\" action=\"/logout\"><button type=\"submit\">退出</button></form>\
         </body></html>"
    ))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct SettingsQuery {
    tab: Option<String>,
}

async fn group_detail(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
    Query(_query): Query<SettingsQuery>,
) -> Response {
    let admin = match require_admin(&state, &headers).await {
        Ok(admin) => admin,
        Err(response) => return response,
    };
    let Some(group) = repo::get_group(&state.pool, group_id).await.ok().flatten() else {
        return (StatusCode::NOT_FOUND, "群组不存在").into_response();
    };
    if !admin.is_superadmin {
        let bound = query_as::<_, (i32,)>(
            "SELECT 1 FROM console_group_access WHERE user_id = $1 AND group_id = $2",
        )
        .bind(admin.console_user_id)
        .bind(group_id)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();
        if bound.is_none() {
            return (StatusCode::NOT_FOUND, "群组不存在").into_response();
        }
    }
    let title = group.title.clone().unwrap_or_default();
    let verify = group.verify_enabled.unwrap_or(false);
    let anti_ad = group.anti_ad_enabled.unwrap_or(true);
    let keywords = group.ad_keywords.clone().unwrap_or_default();
    let channels = repo::channels_for_group(&state.pool, group_id).await.unwrap_or_default();
    let channel_items = channels
        .iter()
        .map(|c| {
            format!(
                "<li>{} ({})</li>",
                c.title.clone().unwrap_or_else(|| c.channel_id.unwrap_or(0).to_string()),
                c.channel_id.unwrap_or(0)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    Html(format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title} · luygroup</title></head><body>\
         <h1>{title} <small>({group_id})</small></h1>\
         <form method=\"post\" action=\"/groups/{group_id}/settings\">\
           <label><input type=\"checkbox\" name=\"verify_enabled\" value=\"on\" \
             {verify_checked}> 启用进群验证</label><br>\
           <label><input type=\"checkbox\" name=\"anti_ad_enabled\" value=\"on\" \
             {ad_checked}> 启用反广告</label><br>\
           <label>关键词<br><textarea name=\"ad_keywords\" rows=\"3\">{keywords}</textarea></label><br>\
           <button type=\"submit\">保存设置</button>\
         </form>\
         <h2>必关频道</h2><ul>{channel_items}</ul>\
         <p><a href=\"/groups/{group_id}/verifications\">验证记录</a> | \
            <a href=\"/groups/{group_id}/warnings\">警告</a> | \
            <a href=\"/groups/{group_id}/members\">成员</a></p>\
         <p><a href=\"/groups\">返回群组列表</a></p>\
         </body></html>",
        verify_checked = if verify { "checked" } else { "" },
        ad_checked = if anti_ad { "checked" } else { "" },
    ))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct GroupSettingsPayload {
    verify_enabled: Option<String>,
    anti_ad_enabled: Option<String>,
    ad_keywords: Option<String>,
}

async fn group_settings(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
    Form(payload): Form<GroupSettingsPayload>,
) -> Response {
    let admin = match require_admin(&state, &headers).await {
        Ok(admin) => admin,
        Err(response) => return response,
    };
    let Some(group) = repo::get_group(&state.pool, group_id).await.ok().flatten() else {
        return (StatusCode::NOT_FOUND, "群组不存在").into_response();
    };
    if !admin.is_superadmin {
        let bound = query_as::<_, (i32,)>(
            "SELECT 1 FROM console_group_access WHERE user_id = $1 AND group_id = $2",
        )
        .bind(admin.console_user_id)
        .bind(group_id)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();
        if bound.is_none() {
            return (StatusCode::NOT_FOUND, "群组不存在").into_response();
        }
    }
    let _ = &group;
    let _ = sqlx::query(
        "UPDATE groups SET \
           verify_enabled = $2, \
           anti_ad_enabled = $3, \
           ad_keywords = $4, \
           updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(group_id)
    .bind(payload.verify_enabled.is_some())
    .bind(payload.anti_ad_enabled.is_some())
    .bind(payload.ad_keywords.unwrap_or_default())
    .execute(&state.pool)
    .await;
    Redirect::to(&format!("/groups/{group_id}?msg=saved")).into_response()
}

async fn check_group_access(
    state: &WebState,
    admin: &AuthedAdmin,
    group_id: i64,
) -> Option<lg_db::models::Groups> {
    let group = repo::get_group(&state.pool, group_id).await.ok().flatten()?;
    if !admin.is_superadmin {
        let bound = query_as::<_, (i32,)>(
            "SELECT 1 FROM console_group_access WHERE user_id = $1 AND group_id = $2",
        )
        .bind(admin.console_user_id)
        .bind(group_id)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();
        bound?;
    }
    Some(group)
}

fn fmt_dt(value: Option<chrono::NaiveDateTime>) -> String {
    value.map_or_else(|| "-".to_owned(), |d| d.format("%Y-%m-%d %H:%M").to_string())
}

async fn group_verifications(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
) -> Response {
    let admin = match require_admin(&state, &headers).await {
        Ok(admin) => admin,
        Err(response) => return response,
    };
    if check_group_access(&state, &admin, group_id).await.is_none() {
        return (StatusCode::NOT_FOUND, "群组不存在").into_response();
    }
    let rows = sqlx::query_as::<_, lg_db::models::Verifications>(
        "SELECT * FROM verifications WHERE group_id = $1 ORDER BY id DESC LIMIT 200",
    )
    .bind(group_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let body = rows
        .iter()
        .map(|v| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                v.id,
                v.user_id.unwrap_or(0),
                v.status.clone().unwrap_or_default(),
                fmt_dt(v.created_at),
                fmt_dt(v.passed_at),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    Html(format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <title>验证记录 · luygroup</title></head><body>\
         <h1>验证记录 <small>({group_id})</small></h1>\
         <table><thead><tr><th>ID</th><th>用户</th><th>状态</th><th>创建</th><th>通过</th></tr></thead>\
         <tbody>{body}</tbody></table>\
         <p><a href=\"/groups/{group_id}\">返回群组</a></p></body></html>"
    ))
    .into_response()
}

async fn group_warnings(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
) -> Response {
    let admin = match require_admin(&state, &headers).await {
        Ok(admin) => admin,
        Err(response) => return response,
    };
    if check_group_access(&state, &admin, group_id).await.is_none() {
        return (StatusCode::NOT_FOUND, "群组不存在").into_response();
    }
    let rows = sqlx::query_as::<_, lg_db::models::Warnings>(
        "SELECT * FROM warnings WHERE group_id = $1 ORDER BY id DESC LIMIT 200",
    )
    .bind(group_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let body = rows
        .iter()
        .map(|w| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                w.id,
                w.user_id.unwrap_or(0),
                w.action.clone().unwrap_or_default(),
                w.source.clone().unwrap_or_default(),
                w.reason.clone().unwrap_or_default(),
                fmt_dt(w.created_at),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    Html(format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <title>警告 · luygroup</title></head><body>\
         <h1>警告 <small>({group_id})</small></h1>\
         <table><thead><tr><th>ID</th><th>用户</th><th>动作</th><th>来源</th><th>原因</th><th>时间</th></tr></thead>\
         <tbody>{body}</tbody></table>\
         <p><a href=\"/groups/{group_id}\">返回群组</a></p></body></html>"
    ))
    .into_response()
}

async fn group_members(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
) -> Response {
    let admin = match require_admin(&state, &headers).await {
        Ok(admin) => admin,
        Err(response) => return response,
    };
    if check_group_access(&state, &admin, group_id).await.is_none() {
        return (StatusCode::NOT_FOUND, "群组不存在").into_response();
    }
    let rows = sqlx::query_as::<_, lg_db::models::Members>(
        "SELECT * FROM members WHERE group_id = $1 ORDER BY id DESC LIMIT 200",
    )
    .bind(group_id)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let body = rows
        .iter()
        .map(|m| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                m.user_id.unwrap_or(0),
                m.username.clone().unwrap_or_default(),
                m.first_name.clone().unwrap_or_default(),
                if m.is_verified.unwrap_or(false) { "已验证" } else { "未验证" },
                m.points.unwrap_or(0),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    Html(format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <title>成员 · luygroup</title></head><body>\
         <h1>成员 <small>({group_id})</small></h1>\
         <table><thead><tr><th>用户ID</th><th>用户名</th><th>昵称</th><th>验证</th><th>积分</th></tr></thead>\
         <tbody>{body}</tbody></table>\
         <p><a href=\"/groups/{group_id}\">返回群组</a></p></body></html>"
    ))
    .into_response()
}

async fn epay_notify(
    State(state): State<WebState>,
    Form(params): Form<std::collections::BTreeMap<String, String>>,
) -> Response {
    match lg_core::payment::verify_callback(&params, &state.epay_pid, &state.epay_key) {
        Ok(callback) => {
            let _ = repo::settle_payment_order(
                &state.pool,
                &callback.order_no,
                callback.amount_cents,
                &callback.trade_no,
            )
            .await;
            (StatusCode::OK, "success").into_response()
        }
        Err(error) => (StatusCode::BAD_REQUEST, format!("fail: {error}")).into_response(),
    }
}

pub fn router(pool: PgPool, secret: String, epay_pid: String, epay_key: String) -> Router {
    let state = WebState { pool, secret, epay_pid, epay_key };
    Router::new()
        .route("/login", get(login_page).post(login_submit))
        .route("/console", get(console_login))
        .route("/logout", post(logout))
        .route("/groups", get(groups_page))
        .route("/groups/{group_id}", get(group_detail))
        .route("/groups/{group_id}/settings", post(group_settings))
        .route("/groups/{group_id}/verifications", get(group_verifications))
        .route("/groups/{group_id}/warnings", get(group_warnings))
        .route("/groups/{group_id}/members", get(group_members))
        .route("/payments/epay/notify", post(epay_notify))
        .with_state(state)
}
