//! Web control panel: axum routes rendering Leptos SSR views.
#![deny(unsafe_code)]

use axum::{Router, extract::State, response::Html, routing::get};
use leptos::prelude::*;
use lg_db::PgPool;

#[derive(Clone)]
pub struct WebState {
    pub pool: PgPool,
}

fn groups_view(groups: Vec<(i64, String)>) -> impl IntoView {
    let items = groups
        .into_iter()
        .map(|(id, title)| {
            view! {
                <li>
                    <a href=format!("/groups/{id}")>{title}</a>
                    <span class="faint">" ("{id}")"</span>
                </li>
            }
        })
        .collect_view();
    view! {
        <html lang="zh-CN">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>"luygroup 控制台"</title>
            </head>
            <body>
                <h1>"群组"</h1>
                <ul class="groups">{items}</ul>
            </body>
        </html>
    }
}

async fn groups_page(State(state): State<WebState>) -> Html<String> {
    let rows = sqlx::query_as::<_, (i64, String)>(
        "SELECT id, COALESCE(title, '') FROM groups \
         WHERE chat_type IN ('group','supergroup') ORDER BY updated_at DESC NULLS LAST, id DESC",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let html = groups_view(rows).into_view().to_html().replace("<!>", "");
    Html(html)
}

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/groups", get(groups_page))
        .with_state(WebState { pool })
}
