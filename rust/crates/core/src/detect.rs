//! Local (non-AI) advertising detection, ported from the Python `detect.py`.
//!
//! Rules are conservative: strong link/contact/money signals only. The AI layer
//! (future phase) handles subtle cases.

use std::sync::LazyLock;

use regex::Regex;

/// Built-in advertising patterns and their human-readable reasons.
static AD_PATTERNS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    let raw: &[(&str, &str)] = &[
        (r"(?i)(?:https?://|www\.)\S+", "包含外链"),
        (r"(?i)(?:t\.me|telegram\.me|telegram\.dog)/[A-Za-z0-9_+/\-]+", "包含 Telegram 链接"),
        (r"(联系|私聊|私信|加|找|咨询|关注)\s*@[A-Za-z][A-Za-z0-9_]{4,31}", "诱导联系用户名"),
        (r"(?:^|[^0-9])(?:\+?86[-\s]?)?1[3-9][0-9]{9}(?:[^0-9]|$)", "包含手机号"),
        (r"(?i)(加|＋|\+)\s*(微信|vx|v信|薇信|qq|扣扣)", "诱导添加联系方式"),
        (r"(?i)(私聊|私信|戳我|找我|联系我).{0,12}(优惠|价格|购买|下单|代理|合作)", "诱导私聊交易"),
        (r"(?i)(招|找|收).{0,6}(代理|下线|兼职|刷单|水军)", "招募广告"),
        (r"(?i)(日赚|日入|躺赚|稳赚|包赚|月入过万|零成本|高额回报)", "收益诱导广告"),
        (r"(博彩|菠菜|下注|投注|开户|返水|返利|博彩平台)", "博彩广告"),
        (r"(空投|撸羊毛|币圈|USDT|泰达币|虚拟币|炒币|挖矿)", "币圈广告"),
        (r"(成人视频|裸聊|约炮|色情|黄片|楼凤)", "色情广告"),
        (r"(代开发票|办证|洗钱|黑产|接码|卡商|跑分)", "黑产广告"),
        (r"(?i)(翻墙|机场节点|VPN|科学上网).{0,10}(购买|订阅|联系|优惠)", "翻墙广告"),
        (r"(频道|群组).{0,8}(推广|引流|涨粉|互推)", "频道推广"),
        (r"(?i)(出|售|卖|收|求购|转|转让).{0,6}(VPS|VDS|独服|服务器|节点|机场|订阅|账号|会员|流量|IP|鸡|小鸡|母鸡|云盘|网盘)", "商品/账号交易广告"),
        (r"(?i)(低价|特价|优惠|折扣|促销|白菜价|清仓|甩卖|补货|现货).{0,10}(VPS|VDS|独服|服务器|节点|机场|订阅|账号|会员|套餐|流量|IP)", "低价促销广告"),
        (r"(?i)(合租|拼车|上车|发车|车队|拼团).{0,10}(VPS|VDS|独服|服务器|节点|机场|订阅|套餐|流量)", "合租/拼车广告"),
        (r"(?i)(批发|代理|分销|返佣|招代理|招下线|招商).{0,10}(VPS|VDS|独服|服务器|节点|机场|订阅|账号|会员|套餐)", "批发/代理广告"),
        (r"(?i)\b(?:wholesale|reseller|affiliate|dropshipping?)\b.{0,40}\b(?:supply|supplier|available|order|price|stock)\b", "批发/代发广告"),
        (r"(?i)\bbulk\s*orders?\b", "批量订单广告"),
        (r"(?i)\b(?:dm|pm|inbox)\s+(?:to|me|for)\b.{0,30}\b(?:price|order|buy|purchase|negotiat\w*|details?)\b", "引导私聊交易"),
        (r"(?i)\b(?:telegram|tg)\s*(?:channel|group|bot)\b.{0,20}\b(?:join|subscribe|follow)\b", "频道/群组推广"),
    ];
    raw.iter()
        .filter_map(|(pattern, reason)| Regex::new(pattern).ok().map(|re| (re, *reason)))
        .collect()
});

static DOMAIN_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)(?:https?://|www\.)([^\s/]+)").ok());

/// Group-level local detection policy.
#[derive(Debug, Clone, Default)]
pub struct AdPolicy {
    pub keywords: Vec<String>,
    pub allowed_domains: Vec<String>,
    pub max_length: usize,
    pub block_forwarded: bool,
}

/// Result of a local check.
#[derive(Debug, Clone)]
pub struct Detection {
    pub hit: bool,
    pub source: &'static str,
    pub reason: String,
    pub action: &'static str,
}

impl Detection {
    fn miss() -> Self {
        Self { hit: false, source: "", reason: String::new(), action: "delete" }
    }

    fn hit(source: &'static str, reason: impl Into<String>, action: &'static str) -> Self {
        Self { hit: true, source, reason: reason.into(), action }
    }
}

/// Extract hostnames from links in a message.
#[must_use]
pub fn extract_domains(text: &str) -> Vec<String> {
    let Some(re) = DOMAIN_RE.as_ref() else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for cap in re.captures_iter(text) {
        if let Some(host) = cap.get(1) {
            let host = host
                .as_str()
                .to_lowercase()
                .trim_end_matches('.')
                .split(':')
                .next()
                .unwrap_or("")
                .to_owned();
            if !host.is_empty() && !out.contains(&host) {
                if let Some(stripped) = host.strip_prefix("www.") {
                    if !out.contains(&stripped.to_owned()) {
                        out.push(stripped.to_owned());
                    }
                }
                out.push(host);
            }
        }
    }
    out
}

/// Whether `host` matches an allow-listed domain or one of its subdomains.
#[must_use]
pub fn domain_allowed(host: &str, allowed: &[String]) -> bool {
    allowed
        .iter()
        .any(|d| host == d || host.ends_with(&format!(".{d}")))
}

/// Run the local checks (keyword, length, forward, built-in patterns).
#[must_use]
pub fn check_local(text: &str, policy: &AdPolicy, forwarded_from_channel: bool) -> Detection {
    if policy.block_forwarded && forwarded_from_channel {
        return Detection::hit("forward", "禁止转发频道消息", "delete");
    }
    if policy.max_length > 0 && text.chars().count() > policy.max_length {
        return Detection::hit("length", format!("消息过长（>{}）", policy.max_length), "warn");
    }
    let lower = text.to_lowercase();
    for keyword in &policy.keywords {
        if !keyword.is_empty() && lower.contains(&keyword.to_lowercase()) {
            return Detection::hit("keyword", format!("命中关键词：{keyword}"), "warn");
        }
    }

    let domains = extract_domains(text);
    let all_links_allowed = !domains.is_empty() && domains.iter().all(|d| domain_allowed(d, &policy.allowed_domains));
    for (pattern, reason) in AD_PATTERNS.iter() {
        let Some(matched) = pattern.find(text) else { continue };
        let value = matched.as_str();
        let is_link = value.starts_with("http://")
            || value.starts_with("https://")
            || value.starts_with("www.")
            || value.contains("://");
        if is_link {
            let host = extract_domains(value).into_iter().next().unwrap_or_default();
            if !host.is_empty() && domain_allowed(&host, &policy.allowed_domains) {
                continue;
            }
        }
        if all_links_allowed {
            continue;
        }
        return Detection::hit("builtin", *reason, "warn");
    }
    Detection::miss()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> AdPolicy {
        AdPolicy::default()
    }

    #[test]
    fn detects_external_link() {
        assert!(check_local("看这个 https://spam.example/x", &policy(), false).hit);
    }

    #[test]
    fn detects_phone_and_keyword() {
        assert!(check_local("联系我 13812345678", &policy(), false).hit);
        let p = AdPolicy { keywords: vec!["代充".into()], ..AdPolicy::default() };
        let hit = check_local("低价代充话费", &p, false);
        assert!(hit.hit && hit.source == "keyword");
    }

    #[test]
    fn allows_whitelisted_domain() {
        let p = AdPolicy { allowed_domains: vec!["example.com".into()], ..AdPolicy::default() };
        assert!(!check_local("看 https://example.com/page", &p, false).hit);
        assert!(check_local("看 https://evil.example.net/x", &p, false).hit);
    }

    #[test]
    fn block_forwarded_wins() {
        let p = AdPolicy { block_forwarded: true, ..AdPolicy::default() };
        assert!(check_local("正常内容", &p, true).hit);
        assert!(!check_local("正常内容", &p, false).hit);
    }

    #[test]
    fn clean_text_misses() {
        assert!(!check_local("今天天气不错，一起讨论服务器运维", &policy(), false).hit);
    }
}
