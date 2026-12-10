//! Web control panel: minijinja rendering of the original Jinja2 templates
//! with the original CSS, backed by PostgreSQL.
#![deny(unsafe_code)]

pub mod entitlements;
pub mod templates;

use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    Form, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use entitlements::Entitlements;
use lg_core::{hash, session};
use lg_db::{PgPool, models::Groups, repo};
use minijinja::{Value, context};
use serde::Deserialize;
use serde_json::json;
use sqlx::query_as;
use templates::Renderer;
use tower_http::services::ServeDir;

const SESSION_COOKIE: &str = "groupguard_session";
const SESSION_TTL: i64 = 86_400;

const FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="14" fill="#0b1020"/><path d="M32 8l20 8v16c0 13-8 20-20 24C20 52 12 45 12 32V16z" fill="none" stroke="#4f8cff" stroke-width="4"/><path d="M22 32l7 7 14-15" fill="none" stroke="#22d3a6" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

#[derive(Clone)]
pub struct WebState {
    pub pool: PgPool,
    pub secret: String,
    pub epay_pid: String,
    pub epay_key: String,
    pub renderer: Arc<Renderer>,
}

struct ConsoleIdentity {
    ent: Entitlements,
    telegram_id: i64,
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for pair in raw.split(';') {
        let mut parts = pair.trim().splitn(2, '=');
        if parts.next() == Some(name) {
            return parts.next().map(str::to_owned);
        }
    }
    None
}

async fn authed(state: &WebState, headers: &HeaderMap) -> Option<ConsoleIdentity> {
    let token = cookie_value(headers, SESSION_COOKIE)?;
    let telegram_id = session::verify(&state.secret, &token)?;
    let row = query_as::<_, (String, String, i32)>(
        "SELECT role, COALESCE(display_name, ''), balance_cents \
         FROM console_users WHERE telegram_id = $1 AND is_active = TRUE",
    )
    .bind(telegram_id)
    .fetch_optional(&state.pool)
    .await
    .ok()??;
    let ent = Entitlements::for_role(&row.0, &row.1, telegram_id, row.2);
    Some(ConsoleIdentity { ent, telegram_id })
}

async fn require_admin(
    state: &WebState,
    headers: &HeaderMap,
) -> Result<ConsoleIdentity, Response> {
    authed(state, headers).await.ok_or_else(|| Redirect::to("/login").into_response())
}

fn query_json(params: &HashMap<String, String>) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for (key, value) in params {
        map.insert(key.clone(), json!(value));
    }
    serde_json::Value::Object(map)
}

#[allow(clippy::too_many_arguments)]
fn base_context(
    identity: &ConsoleIdentity,
    path: &str,
    params: &HashMap<String, String>,
    can: Value,
) -> Value {
    let ent = identity.ent.clone();
    context! {
        request => Value::from_serialize(&json!({
            "url": {"path": path},
            "query_params": query_json(params),
        })),
        can => can,
        ent => Value::from_serialize(&json!({
            "is_superadmin": ent.is_superadmin,
            "display_name": ent.display_name,
            "role": ent.role,
        })),
        console_user => Value::from_serialize(&json!({
            "telegram_id": identity.telegram_id,
            "display_name": ent.display_name,
        })),
        role_label => ent.role_label(),
        available_balance => ent.balance_display(),
        tabs => Value::from_serialize(&ent.visible_tabs()),
    }
}

fn can_function(ent: &Entitlements) -> Value {
    let ent = ent.clone();
    Value::from_function(move |feature: String| ent.can(&feature))
}

fn page(state: &WebState, template: &str, ctx: Value) -> Response {
    match state.renderer.render(template, ctx) {
        Ok(html) => Html(html).into_response(),
        Err(error) => {
            tracing::error!(%error, template, "render failed");
            (StatusCode::INTERNAL_SERVER_ERROR, "页面渲染失败").into_response()
        }
    }
}

fn flash_redirect(url: &str, msg: &str) -> Response {
    let separator = if url.contains('?') { '&' } else { '?' };
    Redirect::to(&format!("{url}{separator}msg={msg}")).into_response()
}

// ---------------------------------------------------------------------------
// Auth pages
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct LoginQuery {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    next: Option<String>,
}

async fn login_page(
    State(state): State<WebState>,
    Query(query): Query<LoginQuery>,
) -> Response {
    let ctx = context! {
        error => query.error.unwrap_or_default(),
        next_url => query.next.unwrap_or_default(),
    };
    page(&state, "login.html", ctx)
}

async fn finish_login(state: &WebState, telegram_id: i64) -> Response {
    let session_token = session::sign(&state.secret, telegram_id, SESSION_TTL);
    let _ = sqlx::query("UPDATE console_users SET token_hash = '' WHERE telegram_id = $1")
        .bind(telegram_id)
        .execute(&state.pool)
        .await;
    let mut response = Redirect::to("/groups").into_response();
    if let Ok(value) = format!(
        "{SESSION_COOKIE}={session_token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_TTL}"
    )
    .parse::<axum::http::HeaderValue>()
    {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
}

async fn exchange_token(state: &WebState, raw: &str) -> Option<i64> {
    let token_hash = hash::sha256_hex(raw.trim());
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

#[derive(Debug, Deserialize)]
struct LoginPayload {
    token: String,
}

async fn login_submit(
    State(state): State<WebState>,
    Form(payload): Form<LoginPayload>,
) -> Response {
    match exchange_token(&state, &payload.token).await {
        Some(telegram_id) => finish_login(&state, telegram_id).await,
        None => Redirect::to("/login?error=登录码无效或已过期").into_response(),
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
        None => Redirect::to("/login?error=登录码无效或已过期").into_response(),
    }
}

async fn logout() -> Response {
    let mut response = Redirect::to("/login").into_response();
    if let Ok(value) = format!("{SESSION_COOKIE}=deleted; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
        .parse::<axum::http::HeaderValue>()
    {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
}

async fn favicon() -> Response {
    (
        [(header::CONTENT_TYPE, "image/svg+xml")],
        FAVICON_SVG,
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// Dashboard
// ---------------------------------------------------------------------------

async fn dashboard(
    State(state): State<WebState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let identity = match require_admin(&state, &headers).await {
        Ok(identity) => identity,
        Err(response) => return response,
    };

    async fn scalar(pool: &PgPool, sql: &str) -> i64 {
        sqlx::query_scalar::<_, i64>(sql)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
    }

    let pool = &state.pool;
    let groups_total = scalar(pool, "SELECT COUNT(*) FROM groups WHERE chat_type IN ('group','supergroup')").await;
    let active_groups = scalar(pool, "SELECT COUNT(*) FROM groups WHERE chat_type IN ('group','supergroup') AND is_active = TRUE").await;
    let members_total = scalar(pool, "SELECT COUNT(*) FROM members").await;
    let messages_total = scalar(pool, "SELECT COALESCE(SUM(message_count), 0) FROM groups").await;
    let warnings_total = scalar(pool, "SELECT COUNT(*) FROM warnings WHERE active = TRUE").await;
    let reports_total = if identity.ent.can("reports") {
        scalar(pool, "SELECT COUNT(*) FROM reports").await
    } else {
        0
    };
    let blacklist_total = if identity.ent.can("global_blacklist") {
        scalar(pool, "SELECT COUNT(*) FROM global_blacklist").await
    } else {
        0
    };

    let today = lg_core::day_key();
    let start = {
        let date = chrono::NaiveDate::parse_from_str(&today, "%Y-%m-%d")
            .unwrap_or(chrono::Utc::now().date_naive());
        (date - chrono::Duration::days(13))
            .format("%Y-%m-%d")
            .to_string()
    };
    let stat_rows = query_as::<_, (String, i32, i32, i32, i32)>(
        "SELECT day, messages, joins, bans, ai_requests FROM group_daily_stats WHERE day >= $1",
    )
    .bind(&start)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let mut by_day: HashMap<String, (i32, i32, i32, i32)> = HashMap::new();
    for (day, messages, joins, bans, ai) in stat_rows {
        let entry = by_day.entry(day).or_insert((0, 0, 0, 0));
        entry.0 += messages;
        entry.1 += joins;
        entry.2 += bans;
        entry.3 += ai;
    }
    let mut series = Vec::new();
    for offset in (0..14).rev() {
        let date = chrono::Utc::now().date_naive() - chrono::Duration::days(offset);
        let key = date.format("%Y-%m-%d").to_string();
        let entry = by_day.get(&key).copied().unwrap_or((0, 0, 0, 0));
        series.push(json!({
            "day": key,
            "label": key.get(5..).unwrap_or(key.as_str()),
            "messages": entry.0,
            "joins": entry.1,
            "bans": entry.2,
            "ai": entry.3,
        }));
    }
    let max_messages = series
        .iter()
        .map(|p| p["messages"].as_i64().unwrap_or(0))
        .max()
        .unwrap_or(1)
        .max(1);

    let recent_groups: Vec<Groups> = sqlx::query_as(
        "SELECT * FROM groups WHERE chat_type IN ('group','supergroup') \
         ORDER BY updated_at DESC NULLS LAST, id DESC LIMIT 6",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    let recent_logs: Vec<lg_db::models::AdminLogs> = sqlx::query_as(
        "SELECT * FROM admin_logs ORDER BY id DESC LIMIT 10",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let today_stats = by_day.get(&today).copied().unwrap_or((0, 0, 0, 0));
    let today_ai = if identity.ent.can("ai") { today_stats.3 } else { 0 };

    let ctx = context! {
        groups_total => groups_total,
        active_groups => active_groups,
        members_total => members_total,
        messages_total => messages_total,
        warnings_total => warnings_total,
        reports_total => reports_total,
        blacklist_total => blacklist_total,
        today_messages => today_stats.0,
        today_joins => today_stats.1,
        today_bans => today_stats.2,
        today_ai => today_ai,
        today_hits => 0,
        recent_groups => Value::from_serialize(&serde_json::to_value(&recent_groups).unwrap_or_default()),
        recent_logs => Value::from_serialize(&serde_json::to_value(&recent_logs).unwrap_or_default()),
        series => Value::from_serialize(&series),
        max_messages => max_messages,
        ..base_context(&identity, "/", &params, can_function(&identity.ent)),
    };
    page(&state, "dashboard.html", ctx)
}

// ---------------------------------------------------------------------------
// Groups list
// ---------------------------------------------------------------------------

async fn groups_page(
    State(state): State<WebState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let identity = match require_admin(&state, &headers).await {
        Ok(identity) => identity,
        Err(response) => return response,
    };
    let pool = &state.pool;
    let q = params.get("q").cloned().unwrap_or_default();
    let like = format!("%{q}%");
    let groups: Vec<Groups> = sqlx::query_as(
        "SELECT * FROM groups WHERE chat_type IN ('group','supergroup') \
           AND (title ILIKE $1 OR username ILIKE $1) \
         ORDER BY updated_at DESC NULLS LAST, id DESC LIMIT 300",
    )
    .bind(&like)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let mut counts = serde_json::Map::new();
    let mut owners = serde_json::Map::new();
    if !groups.is_empty() {
        let ids: Vec<i64> = groups.iter().map(|g| g.id).collect();
        let count_rows = query_as::<_, (i64, i64)>(
            "SELECT group_id, COUNT(*) FROM members WHERE group_id = ANY($1) GROUP BY group_id",
        )
        .bind(&ids)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
        for (group_id, count) in count_rows {
            counts.insert(group_id.to_string(), json!(count));
        }
        let owner_rows = query_as::<_, (i64, String, String, i64)>(
            "SELECT ga.group_id, COALESCE(cu.display_name, ''), COALESCE(cu.username, ''), cu.telegram_id \
             FROM console_group_access ga JOIN console_users cu ON cu.id = ga.user_id \
             WHERE ga.group_id = ANY($1) AND ga.role = 'owner' \
             ORDER BY ga.id ASC",
        )
        .bind(&ids)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
        for (group_id, display_name, username, telegram_id) in owner_rows {
            owners.insert(
                group_id.to_string(),
                json!({"display_name": display_name, "username": username, "telegram_id": telegram_id}),
            );
        }
    }

    let bot_username = lg_core::AppConfig::load()
        .map(|config| config.bot.username)
        .unwrap_or_default();

    let ctx = context! {
        groups => Value::from_serialize(&serde_json::to_value(&groups).unwrap_or_default()),
        counts => Value::from_serialize(&serde_json::Value::Object(counts)),
        owners => Value::from_serialize(&serde_json::Value::Object(owners)),
        q => q,
        bot_username => bot_username,
        ..base_context(&identity, "/groups", &params, can_function(&identity.ent)),
    };
    page(&state, "groups.html", ctx)
}

// ---------------------------------------------------------------------------
// Group detail (real template; tabs fill in progressively)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct GroupQuery {
    tab: Option<String>,
    #[serde(default)]
    q: String,
    #[serde(default)]
    show_left: String,
}

async fn group_detail(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
    Query(query): Query<GroupQuery>,
) -> Response {
    let identity = match require_admin(&state, &headers).await {
        Ok(identity) => identity,
        Err(response) => return response,
    };
    let pool = &state.pool;
    let Some(group) = repo::get_group(pool, group_id).await.ok().flatten() else {
        return (StatusCode::NOT_FOUND, "群组不存在").into_response();
    };
    if !identity.ent.is_superadmin {
        let bound = query_as::<_, (i32,)>(
            "SELECT 1 FROM console_group_access WHERE user_id = $1 AND group_id = $2",
        )
        .bind(identity.telegram_id)
        .bind(group_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();
        if bound.is_none() {
            return (StatusCode::NOT_FOUND, "群组不存在").into_response();
        }
    }

    let mut tab = query.tab.clone().unwrap_or_else(|| "settings".to_owned());
    if !identity.ent.tab_allowed(&tab) {
        tab = "settings".to_owned();
    }

    let mut params: HashMap<String, String> = HashMap::new();
    params.insert("tab".to_owned(), tab.clone());
    if !query.q.is_empty() {
        params.insert("q".to_owned(), query.q.clone());
    }

    let bot_username = lg_core::AppConfig::load()
        .map(|config| config.bot.username)
        .unwrap_or_default();

    let ctx = context! {
        group => Value::from_serialize(&serde_json::to_value(&group).unwrap_or_default()),
        tab => tab,
        gid => group_id,
        bot_username => bot_username,
        q => query.q,
        show_left => query.show_left == "1",
        ..base_context(&identity, &format!("/groups/{group_id}"), &params, can_function(&identity.ent)),
    };
    page(&state, "group.html", ctx)
}

// ---------------------------------------------------------------------------
// Settings save (form posts)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct GroupSettingsPayload {
    #[serde(default)]
    verify_enabled: Option<String>,
    #[serde(default)]
    anti_ad_enabled: Option<String>,
    #[serde(default)]
    ad_keywords: Option<String>,
}

async fn group_settings(
    State(state): State<WebState>,
    headers: HeaderMap,
    Path(group_id): Path<i64>,
    Form(payload): Form<GroupSettingsPayload>,
) -> Response {
    let identity = match require_admin(&state, &headers).await {
        Ok(identity) => identity,
        Err(response) => return response,
    };
    if !identity.ent.is_superadmin {
        let bound = query_as::<_, (i32,)>(
            "SELECT 1 FROM console_group_access WHERE user_id = $1 AND group_id = $2",
        )
        .bind(identity.telegram_id)
        .bind(group_id)
        .fetch_optional(&state.pool)
        .await
        .ok()
        .flatten();
        if bound.is_none() {
            return (StatusCode::NOT_FOUND, "群组不存在").into_response();
        }
    }
    let _ = sqlx::query(
        "UPDATE groups SET verify_enabled = $2, anti_ad_enabled = $3, ad_keywords = $4, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(group_id)
    .bind(payload.verify_enabled.is_some())
    .bind(payload.anti_ad_enabled.is_some())
    .bind(payload.ad_keywords.unwrap_or_default())
    .execute(&state.pool)
    .await;
    flash_redirect(&format!("/groups/{group_id}"), "群设置已保存")
}

// ---------------------------------------------------------------------------
// Epay notify
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Router
// ---------------------------------------------------------------------------

#[allow(clippy::panic)]

// ---------------------------------------------------------------------------
// Secondary pages (render the original templates; data ports progressively)
// ---------------------------------------------------------------------------

async fn simple_page(
    state: &WebState,
    identity: &ConsoleIdentity,
    template: &str,
    path: &str,
    params: &HashMap<String, String>,
    extra: Value,
) -> Response {
    let base = base_context(identity, path, params, can_function(&identity.ent));
    let merged = minijinja::context! { ..base, ..extra };
    page(state, template, merged)
}

async fn ai_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "ai.html", "/ai", &params, context! {
        defaults => Value::from_serialize(&json!({"timeout": 60, "max_context_messages": 8})),
        providers => Value::from_serialize(&Vec::<serde_json::Value>::new()),
        provider_labels => Value::from_serialize(&serde_json::json!({})),
        owner_map => Value::from_serialize(&serde_json::json!({})),
        group_map => Value::from_serialize(&serde_json::json!({})),
        learning => Value::from_serialize(&json!({"total": 0, "hits": 0, "by_kind": {}, "dir": ""})),
        learning_dir => "",
    }).await
}

async fn blacklist_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "blacklist.html", "/blacklist", &params, context! {}).await
}

async fn reports_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "reports.html", "/reports", &params, context! {}).await
}

async fn stats_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "stats.html", "/stats", &params, context! {}).await
}

async fn users_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "users.html", "/users", &params, context! {}).await
}

async fn account_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "account.html", "/account", &params, context! {}).await
}

async fn payments_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "payment_channels.html", "/payments", &params, context! {}).await
}

async fn payment_orders_page(State(state): State<WebState>, headers: HeaderMap, Query(params): Query<HashMap<String, String>>) -> Response {
    let identity = match require_admin(&state, &headers).await { Ok(i) => i, Err(r) => return r };
    simple_page(&state, &identity, "payment_orders.html", "/payments/orders", &params, context! {}).await
}

#[allow(clippy::panic)]
pub fn router(pool: PgPool, secret: String, epay_pid: String, epay_key: String) -> Router {
    let renderer = Arc::new(Renderer::load().unwrap_or_else(|error| {
        panic!("failed to load templates: {error}");
    }));
    let state = WebState {
        pool,
        secret,
        epay_pid,
        epay_key,
        renderer,
    };
    let static_dir = templates::templates_dir()
        .parent()
        .map_or_else(|| std::path::PathBuf::from("static"), |p| p.join("static"));
    Router::new()
        .route("/", get(dashboard))
        .route("/login", get(login_page).post(login_submit))
        .route("/console", get(console_login))
        .route("/logout", post(logout))
        .route("/favicon.svg", get(favicon))
        .route("/groups", get(groups_page))
        .route("/groups/{group_id}", get(group_detail))
        .route("/groups/{group_id}/settings", post(group_settings))
        .route("/ai", get(ai_page))
        .route("/blacklist", get(blacklist_page))
        .route("/reports", get(reports_page))
        .route("/stats", get(stats_page))
        .route("/users", get(users_page))
        .route("/account", get(account_page))
        .route("/payments", get(payments_page))
        .route("/payments/orders", get(payment_orders_page))
        .route("/payments/epay/notify", post(epay_notify))
        .nest_service("/static", ServeDir::new(static_dir))
        .with_state(state)
}
