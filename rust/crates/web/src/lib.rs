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

async fn login_submit(
    State(state): State<WebState>,
    Form(payload): Form<LoginPayload>,
) -> Response {
    let token_hash = sha256_hex(payload.token.trim());
    let row = query_as::<_, (i64,)>(
        "SELECT telegram_id FROM console_users \
         WHERE token_hash = $1 AND is_active = TRUE \
           AND (token_expires_at IS NULL OR token_expires_at > NOW())",
    )
    .bind(&token_hash)
    .fetch_optional(&state.pool)
    .await
    .ok()
    .flatten();

    let Some((telegram_id,)) = row else {
        return Redirect::to("/login?err=invalid").into_response();
    };

    let session_token = session::sign(&state.secret, telegram_id, SESSION_TTL);
    // One-time login codes burn on use.
    let _ = sqlx::query("UPDATE console_users SET token_hash = '' WHERE telegram_id = $1")
        .bind(telegram_id)
        .execute(&state.pool)
        .await;
    let body = format!(
        "<!doctype html><html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"refresh\" content=\"0;url=/groups\">\
         </head><body><a href=\"/groups\">继续</a></body></html>"
    );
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

pub fn router(pool: PgPool, secret: String) -> Router {
    let state = WebState { pool, secret };
    Router::new()
        .route("/login", get(login_page).post(login_submit))
        .route("/logout", post(logout))
        .route("/groups", get(groups_page))
        .route("/groups/{group_id}", get(group_detail))
        .route("/groups/{group_id}/settings", post(group_settings))
        .with_state(state)
}
