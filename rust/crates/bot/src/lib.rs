//! Telegram bot (teloxide): long polling, dispatcher and handler modules.
#![deny(unsafe_code)]

use anyhow::Result;
use lg_db::PgPool;
use teloxide::{prelude::*, types::Message};

/// Shared state handed to every handler.
#[derive(Clone)]
pub struct BotState {
    pub pool: PgPool,
}

/// Start Telegram long polling until Ctrl-C / SIGTERM.
pub async fn run(token: String, pool: PgPool) -> Result<()> {
    let bot = Bot::new(token);
    let handler = Update::filter_message().endpoint(handle_message);
    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![BotState { pool }])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
    Ok(())
}

async fn handle_message(bot: Bot, msg: Message, state: BotState) -> ResponseResult<()> {
    if let Some(text) = msg.text() {
        if text.starts_with('/') {
            let chat_id = msg.chat.id.0;
            let user_id = msg.from.as_ref().map_or(0, |u| u.id.0);
            let _ = &state;
            let reply = format!("luygroup rust 已就绪。chat_id={chat_id} user_id={user_id}");
            bot.send_message(msg.chat.id, reply).await?;
        }
    }
    Ok(())
}
