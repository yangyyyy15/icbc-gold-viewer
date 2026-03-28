use chrono::{Local, NaiveDate, NaiveDateTime};
use once_cell::sync::Lazy;
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Mutex};

static HTTP: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .expect("failed to build reqwest client")
});

static CACHE: Lazy<Mutex<Vec<GoldTick>>> = Lazy::new(|| Mutex::new(Vec::new()));

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoldTick {
    pub timestamp: String,
    pub price: f64,
    pub buy_price: Option<f64>,
    pub sell_price: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoldDailyPoint {
    pub date: String,
    pub open: f64,
    pub close: f64,
    pub high: f64,
    pub low: f64,
    pub avg: f64,
    pub change: f64,
    pub change_rate: f64,
    pub points: usize,
}

async fn fetch_icbc_gold_page() -> Result<String, String> {
    let url = "https://m.icbc.com.cn/mpage/precious-metal/list";

    let resp = HTTP
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求工行页面失败: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        return Err(format!("工行页面返回非成功状态: {}", status));
    }

    let text = resp
        .text()
        .await
        .map_err(|e| format!("读取工行页面失败: {e}"))?;

    Ok(text)
}

fn extract_current_gold_price(html: &str) -> Result<f64, String> {
    let candidates = [
        r"人民币账户黄金</[^>]*>\s*<[^>]*>([0-9]+(?:\.[0-9]+)?)",
        r"人民币账户黄金\s*([0-9]+(?:\.[0-9]+)?)",
        r"账户黄金\s*([0-9]+(?:\.[0-9]+)?)",
    ];

    for pattern in candidates {
        let re = Regex::new(pattern).map_err(|e| format!("正则编译失败: {e}"))?;
        if let Some(caps) = re.captures(html) {
            if let Some(m) = caps.get(1) {
                let price = m
                    .as_str()
                    .parse::<f64>()
                    .map_err(|e| format!("解析价格失败: {e}"))?;
                return Ok(price);
            }
        }
    }

    Err("未能从页面中解析出人民币账户黄金价格".into())
}

fn now_string() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn parse_date_from_ts(ts: &str) -> Option<NaiveDate> {
    NaiveDateTime::parse_from_str(ts, "%Y-%m-%d %H:%M:%S")
        .ok()
        .map(|dt| dt.date())
}

fn latest_cached_tick(cache: &[GoldTick]) -> Option<GoldTick> {
    cache.last().cloned()
}

fn group_daily(points: &[GoldTick], days: usize) -> Vec<GoldDailyPoint> {
    let mut grouped: BTreeMap<NaiveDate, Vec<&GoldTick>> = BTreeMap::new();

    for tick in points {
        if let Some(date) = parse_date_from_ts(&tick.timestamp) {
            grouped.entry(date).or_default().push(tick);
        }
    }

    let mut result: Vec<GoldDailyPoint> = grouped
        .into_iter()
        .map(|(date, ticks)| {
            let prices: Vec<f64> = ticks.iter().map(|x| x.price).collect();

            let open = *prices.first().unwrap_or(&0.0);
            let close = *prices.last().unwrap_or(&0.0);
            let high = prices.iter().cloned().fold(f64::MIN, f64::max);
            let low = prices.iter().cloned().fold(f64::MAX, f64::min);
            let sum: f64 = prices.iter().sum();
            let avg = if prices.is_empty() {
                0.0
            } else {
                sum / prices.len() as f64
            };

            let change = close - open;
            let change_rate = if open.abs() < f64::EPSILON {
                0.0
            } else {
                change / open * 100.0
            };

            GoldDailyPoint {
                date: date.format("%Y-%m-%d").to_string(),
                open,
                close,
                high,
                low,
                avg,
                change,
                change_rate,
                points: prices.len(),
            }
        })
        .collect();

    result.sort_by(|a, b| a.date.cmp(&b.date));

    if result.len() > days {
        result = result[result.len() - days..].to_vec();
    }

    result
}

pub async fn refresh_gold_snapshot() -> Result<GoldTick, String> {
    let html = fetch_icbc_gold_page().await?;

    let price = extract_current_gold_price(&html)?;

    let tick = GoldTick {
        timestamp: now_string(),
        price,
        buy_price: None,
        sell_price: None,
    };

    let mut cache = CACHE.lock().map_err(|_| "缓存锁失败".to_string())?;
    cache.push(tick.clone());

    Ok(tick)
}

pub async fn get_gold_daily(days: usize) -> Result<Vec<GoldDailyPoint>, String> {
    let cache = CACHE.lock().map_err(|_| "缓存锁失败".to_string())?;
    Ok(group_daily(&cache, days))
}