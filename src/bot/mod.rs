pub mod join;
pub mod captcha;
pub mod moderation;

use std::sync::Arc;
use crate::config::Config;
use crate::db::DbPool;
use teloxide::prelude::*;

pub async fn run(cfg: Arc<Config>, pool: DbPool) -> anyhow::Result<()> {
    let bot = Bot::new(cfg.bot.token.clone());

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint({
            let cfg = cfg.clone();
            let pool = pool.clone();
            move |bot: Bot, msg: Message| {
                let cfg = cfg.clone();
                let pool = pool.clone();
                async move { join::handle_message(bot, msg, cfg, pool).await }
            }
        }))
        .branch(Update::filter_callback_query().endpoint({
            let pool = pool.clone();
            move |bot: Bot, q: CallbackQuery| {
                let pool = pool.clone();
                async move { join::handle_callback(bot, q, pool).await }
            }
        }))
        .branch(Update::filter_my_chat_member().endpoint({
            let pool = pool.clone();
            move |bot: Bot, u: ChatMemberUpdated| {
                let pool = pool.clone();
                async move { join::handle_my_chat_member(bot, u, pool).await }
            }
        }))
        .branch(Update::filter_chat_member().endpoint({
            let cfg = cfg.clone();
            let pool = pool.clone();
            move |bot: Bot, u: ChatMemberUpdated| {
                let cfg = cfg.clone();
                let pool = pool.clone();
                async move { join::handle_chat_member(bot, u, cfg, pool).await }
            }
        }));

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
    Ok(())
}

pub fn tg_user_link(user_id: i64) -> String {
    format!("<a href='tg://user?id={}'>{}</a>", user_id, user_id)
}

pub async fn is_admin_in_group(pool: &DbPool, bot: &Bot, group_id: i64, user_id: i64) -> bool {
    let _ = pool;
    use teloxide::types::ChatMemberStatus::*;
    match bot.get_chat_member(teloxide::types::ChatId(group_id), teloxide::types::UserId(user_id as u64)).await {
        Ok(m) => matches!(m.status(), Administrator { .. } | Owner { .. }),
        Err(_) => false,
    }
}
