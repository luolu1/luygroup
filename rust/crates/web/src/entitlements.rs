//! Role/subscription entitlements mirrored from the Python `entitlements.py`.

use std::collections::HashSet;

pub const TABS: &[(&str, &str)] = &[
    ("settings", "⚙️ 基础设置"),
    ("moderation", "🛡 反广告与警告"),
    ("ai", "🤖 AI"),
    ("join", "🚪 进群验证"),
    ("admins", "👮 协助管理"),
    ("members", "👥 成员"),
    ("warnings", "⚠️ 警告"),
    ("keywords", "🔑 关键词"),
    ("whitelist", "✅ 白名单"),
    ("channels", "📢 必关频道"),
    ("links", "🔗 联动与通报"),
    ("games", "🎁 积分与竞拍"),
    ("logs", "📋 管理日志"),
    ("reports", "📮 举报"),
];

pub const TAB_FEATURES: &[(&str, &str)] = &[
    ("settings", "settings"),
    ("moderation", "moderation"),
    ("ai", "ai"),
    ("join", "join"),
    ("admins", "admins"),
    ("members", "members"),
    ("warnings", "warnings"),
    ("keywords", "keywords"),
    ("whitelist", "whitelist"),
    ("channels", "channels"),
    ("links", "linkage"),
    ("games", "games"),
    ("logs", "logs"),
    ("reports", "reports"),
];

pub const BASIC_FEATURES: &[&str] = &[
    "settings", "moderation", "members", "warnings", "keywords", "whitelist", "channels",
    "logs", "commands", "join",
];

pub const ADVANCED_FEATURES: &[&str] = &[
    "ai", "ai_providers", "ai_quota", "linkage", "global_blacklist", "reports",
    "verify_advanced", "points", "welcome", "games", "admins", "stats_global", "multi_group",
];

#[derive(Debug, Clone)]
pub struct Entitlements {
    pub is_superadmin: bool,
    pub role: String,
    pub display_name: String,
    pub telegram_id: i64,
    pub balance_cents: i32,
    pub features: HashSet<String>,
}

impl Entitlements {
    #[must_use]
    pub fn for_role(role: &str, display_name: &str, telegram_id: i64, balance_cents: i32) -> Self {
        let is_superadmin = role == "superadmin";
        let mut features: HashSet<String> = HashSet::new();
        if is_superadmin || role == "subscriber" {
            for feature in BASIC_FEATURES.iter().chain(ADVANCED_FEATURES.iter()) {
                features.insert((*feature).to_owned());
            }
        } else {
            for feature in BASIC_FEATURES {
                features.insert((*feature).to_owned());
            }
        }
        Self {
            is_superadmin,
            role: role.to_owned(),
            display_name: display_name.to_owned(),
            telegram_id,
            balance_cents,
            features,
        }
    }

    #[must_use]
    pub fn can(&self, feature: &str) -> bool {
        self.features.contains(feature)
    }

    #[must_use]
    pub fn role_label(&self) -> &'static str {
        match self.role.as_str() {
            "superadmin" => "超级管理员",
            "subscriber" => "订阅用户",
            _ => "普通用户",
        }
    }

    #[must_use]
    pub fn visible_tabs(&self) -> Vec<(&'static str, &'static str)> {
        TABS.iter()
            .copied()
            .filter(|(key, _)| {
                let feature = TAB_FEATURES
                    .iter()
                    .find(|(k, _)| k == key)
                    .map_or("", |(_, f)| *f);
                self.can(feature)
            })
            .collect()
    }

    #[must_use]
    pub fn tab_allowed(&self, tab: &str) -> bool {
        let feature = TAB_FEATURES
            .iter()
            .find(|(k, _)| *k == tab)
            .map_or("", |(_, f)| *f);
        self.can(feature)
    }

    #[must_use]
    pub fn balance_display(&self) -> String {
        format!("¥{}.{:02}", self.balance_cents / 100, self.balance_cents % 100)
    }
}
