use crate::models::{
    AchievementStat, NewsItem, ProtonDbSummary, SteamGridResult, StoreAppDetails, StoreAppSummary,
    StoreFeatured, StoreReviewSnippet, StoreScreenshot,
};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct SteamWebApi {
    client: reqwest::Client,
    featured_cache: Arc<RwLock<Option<StoreFeatured>>>,
    details_cache: Arc<RwLock<HashMap<u32, StoreAppDetails>>>,
    news_cache: Arc<RwLock<HashMap<u32, Vec<NewsItem>>>>,
}

impl SteamWebApi {
    pub fn new() -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .user_agent("OxideSteam/0.1 (native Rust Steam client)")
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .map_err(|e| format!("Failed to build HTTP client: {e}"))?;
        Ok(Self {
            client,
            featured_cache: Arc::new(RwLock::new(None)),
            details_cache: Arc::new(RwLock::new(HashMap::new())),
            news_cache: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn fetch_featured(
        &self,
        country: &str,
        language: &str,
        force_refresh: bool,
    ) -> Result<StoreFeatured, String> {
        if !force_refresh && let Some(cached) = self.featured_cache.read().await.clone() {
            return Ok(cached);
        }

        let url = format!(
            "https://store.steampowered.com/api/featuredcategories?cc={}&l={}",
            url_encode(country),
            url_encode(language)
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Store featured request failed: {e}"))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(format!("Store API returned HTTP {status}"));
        }
        let root: Value = resp
            .json()
            .await
            .map_err(|e| format!("Store featured JSON error: {e}"))?;

        let featured = StoreFeatured {
            specials: parse_category_items(root.get("specials")),
            top_sellers: parse_category_items(root.get("top_sellers")),
            new_releases: parse_category_items(root.get("new_releases")),
            coming_soon: parse_category_items(root.get("coming_soon")),
        };
        *self.featured_cache.write().await = Some(featured.clone());
        Ok(featured)
    }

    pub async fn search_store(
        &self,
        term: &str,
        country: &str,
        language: &str,
    ) -> Result<Vec<StoreAppSummary>, String> {
        let trimmed = term.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let url = format!(
            "https://store.steampowered.com/api/storesearch/?term={}&l={}&cc={}",
            url_encode(trimmed),
            url_encode(language),
            url_encode(country)
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Store search failed: {e}"))?;
        let root: Value = resp
            .json()
            .await
            .map_err(|e| format!("Store search JSON error: {e}"))?;

        let mut results = Vec::new();
        if let Some(items) = root.get("items").and_then(Value::as_array) {
            for item in items {
                let Some(appid) = item.get("id").and_then(Value::as_u64).map(|v| v as u32) else {
                    continue;
                };
                let name = item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Unknown")
                    .to_string();
                let header_image = item
                    .get("tiny_image")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        format!(
                            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{appid}/header.jpg"
                        )
                    });
                let price = item.get("price");
                let final_price_cents = price.and_then(|p| p.get("final")).and_then(Value::as_u64);
                let original_price_cents =
                    price.and_then(|p| p.get("initial")).and_then(Value::as_u64);
                let currency = price
                    .and_then(|p| p.get("currency"))
                    .and_then(Value::as_str)
                    .unwrap_or("USD")
                    .to_string();
                let discount_percent = match (original_price_cents, final_price_cents) {
                    (Some(init), Some(fin)) if init > fin && init > 0 => {
                        (((init - fin) * 100) / init) as u32
                    }
                    _ => 0,
                };
                let platforms = item.get("platforms");
                results.push(StoreAppSummary {
                    appid,
                    name,
                    header_image,
                    discounted: discount_percent > 0,
                    discount_percent,
                    final_price_cents,
                    original_price_cents,
                    currency,
                    windows: platforms
                        .and_then(|p| p.get("windows"))
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    mac: platforms
                        .and_then(|p| p.get("mac"))
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    linux: platforms
                        .and_then(|p| p.get("linux"))
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                });
            }
        }
        Ok(results)
    }

    pub async fn fetch_app_details(
        &self,
        appid: u32,
        country: &str,
        language: &str,
    ) -> Result<StoreAppDetails, String> {
        if let Some(cached) = self.details_cache.read().await.get(&appid).cloned() {
            return Ok(cached);
        }

        let details_url = format!(
            "https://store.steampowered.com/api/appdetails?appids={appid}&cc={}&l={}",
            url_encode(country),
            url_encode(language)
        );
        let reviews_url = format!(
            "https://api.steampowered.com/IUserReviewsService/GetAppReviews/v1/?appid={appid}&language=all&num_per_page=6&purchase_type=all"
        );
        let players_url = format!(
            "https://api.steampowered.com/ISteamUserStats/GetNumberOfCurrentPlayers/v1/?appid={appid}"
        );

        let (details_res, reviews_res, players_res) = tokio::join!(
            self.client.get(&details_url).send(),
            self.client.get(&reviews_url).send(),
            self.client.get(&players_url).send(),
        );

        let root: Value = details_res
            .map_err(|e| format!("App details request failed: {e}"))?
            .json()
            .await
            .map_err(|e| format!("App details JSON error: {e}"))?;

        let entry = root
            .get(appid.to_string())
            .ok_or_else(|| format!("No store data returned for app {appid}"))?;
        if !entry
            .get("success")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return Err(format!("Steam Store has no public page for app {appid}"));
        }
        let data = entry
            .get("data")
            .ok_or_else(|| "Missing data field in store response".to_string())?;

        let mut details = StoreAppDetails {
            appid,
            name: str_field(data, "name"),
            app_type: str_field(data, "type"),
            short_description: strip_html(&str_field(data, "short_description")),
            about_text: strip_html(&str_field(data, "about_the_game")),
            header_image: str_field(data, "header_image"),
            background_image: str_field(data, "background"),
            developers: str_array(data.get("developers")),
            publishers: str_array(data.get("publishers")),
            release_date: data
                .get("release_date")
                .and_then(|r| r.get("date"))
                .and_then(Value::as_str)
                .unwrap_or("Unknown")
                .to_string(),
            is_free: data
                .get("is_free")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            price_formatted: data
                .get("price_overview")
                .and_then(|p| p.get("final_formatted"))
                .and_then(Value::as_str)
                .map(str::to_string),
            discount_percent: data
                .get("price_overview")
                .and_then(|p| p.get("discount_percent"))
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32,
            genres: named_array(data.get("genres")),
            categories: named_array(data.get("categories")),
            screenshots: data
                .get("screenshots")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .take(8)
                        .filter_map(|s| {
                            Some(StoreScreenshot {
                                thumbnail_url: s.get("path_thumbnail")?.as_str()?.to_string(),
                                full_url: s.get("path_full")?.as_str()?.to_string(),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default(),
            metacritic_score: data
                .get("metacritic")
                .and_then(|m| m.get("score"))
                .and_then(Value::as_u64)
                .map(|v| v as u32),
            windows: data
                .get("platforms")
                .and_then(|p| p.get("windows"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            mac: data
                .get("platforms")
                .and_then(|p| p.get("mac"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            linux: data
                .get("platforms")
                .and_then(|p| p.get("linux"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            website: data
                .get("website")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            ..Default::default()
        };

        if let Ok(r_resp) = reviews_res
            && let Ok(r_json) = r_resp.json::<Value>().await
        {
            let r_root = r_json.get("response").unwrap_or(&r_json);
            if let Some(q) = r_root.get("query_summary") {
                details.review_summary = q
                    .get("review_score_desc")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                details.total_positive =
                    q.get("total_positive").and_then(Value::as_u64).unwrap_or(0);
                details.total_negative =
                    q.get("total_negative").and_then(Value::as_u64).unwrap_or(0);
            }
            if let Some(arr) = r_root.get("reviews").and_then(Value::as_array) {
                details.reviews = arr
                    .iter()
                    .filter_map(|rv| {
                        let text = strip_bbcode_and_html(rv.get("review")?.as_str()?);
                        if text.is_empty() {
                            return None;
                        }
                        let playtime_mins = rv
                            .get("author")
                            .and_then(|a| a.get("playtime_forever"))
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        Some(StoreReviewSnippet {
                            author_playtime_hrs: playtime_mins as f32 / 60.0,
                            voted_up: rv.get("voted_up").and_then(Value::as_bool).unwrap_or(true),
                            text: truncate_chars(&text, 420),
                            timestamp: rv
                                .get("timestamp_created")
                                .and_then(Value::as_i64)
                                .unwrap_or(0),
                        })
                    })
                    .collect();
            }
        }

        if let Ok(p_resp) = players_res
            && let Ok(p_json) = p_resp.json::<Value>().await
        {
            details.current_players = p_json
                .get("response")
                .and_then(|r| r.get("player_count"))
                .and_then(Value::as_u64);
        }

        self.details_cache
            .write()
            .await
            .insert(appid, details.clone());
        Ok(details)
    }

    pub async fn fetch_app_news(
        &self,
        appid: u32,
        app_name: &str,
        count: u32,
    ) -> Result<Vec<NewsItem>, String> {
        if let Some(cached) = self.news_cache.read().await.get(&appid).cloned() {
            return Ok(cached);
        }
        let url = format!(
            "https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid={appid}&count={count}&maxlength=0&format=json"
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("News fetch failed for app {appid}: {e}"))?;
        let root: Value = resp
            .json()
            .await
            .map_err(|e| format!("News JSON parse failed: {e}"))?;

        let items: Vec<NewsItem> = root
            .get("appnews")
            .and_then(|a| a.get("newsitems"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|n| NewsItem {
                        gid: str_field(n, "gid"),
                        appid,
                        app_name: app_name.to_string(),
                        title: str_field(n, "title"),
                        url: str_field(n, "url"),
                        author: str_field(n, "author"),
                        contents: truncate_chars(
                            &strip_bbcode_and_html(&str_field(n, "contents")),
                            680,
                        ),
                        feedlabel: str_field(n, "feedlabel"),
                        date: n.get("date").and_then(Value::as_i64).unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default();

        self.news_cache.write().await.insert(appid, items.clone());
        Ok(items)
    }

    pub async fn fetch_protondb_summary(
        &self,
        appid: u32,
    ) -> Result<Option<ProtonDbSummary>, String> {
        let url = format!("https://www.protondb.com/api/v1/reports/summaries/{appid}.json");
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("ProtonDB request failed: {e}"))?;
        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        if !resp.status().is_success() {
            return Err(format!("ProtonDB HTTP {}", resp.status()));
        }
        let v: Value = resp
            .json()
            .await
            .map_err(|e| format!("ProtonDB JSON parse error: {e}"))?;
        let tier = str_field(&v, "tier");
        if tier.is_empty() {
            return Ok(None);
        }
        Ok(Some(ProtonDbSummary {
            appid,
            tier,
            confidence: str_field(&v, "confidence"),
            trending_tier: str_field(&v, "trendingTier"),
            total: v.get("total").and_then(Value::as_u64).unwrap_or(0),
            score: v.get("score").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        }))
    }

    pub async fn fetch_global_achievements(
        &self,
        appid: u32,
    ) -> Result<Vec<AchievementStat>, String> {
        let url = format!(
            "https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/?gameid={appid}"
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Achievements request failed: {e}"))?;
        if !resp.status().is_success() {
            return Ok(Vec::new());
        }
        let v: Value = resp
            .json()
            .await
            .map_err(|e| format!("Achievements JSON error: {e}"))?;
        let mut items: Vec<AchievementStat> = v
            .get("achievementpercentages")
            .and_then(|o| o.get("achievements"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| {
                        let name = a.get("name").and_then(Value::as_str)?.to_string();
                        let pct = a
                            .get("percent")
                            .and_then(|x| {
                                x.as_f64()
                                    .or_else(|| x.as_str().and_then(|s| s.parse::<f64>().ok()))
                            })
                            .unwrap_or(0.0) as f32;
                        Some(AchievementStat {
                            name,
                            global_percent: pct,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        items.sort_by(|a, b| {
            b.global_percent
                .partial_cmp(&a.global_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(items)
    }

    pub async fn search_steamgriddb_grids(
        &self,
        api_key: &str,
        appid: u32,
    ) -> Result<Vec<SteamGridResult>, String> {
        if api_key.trim().is_empty() {
            return Err("Add your SteamGridDB API key in Settings first".to_string());
        }
        let url = format!("https://www.steamgriddb.com/api/v2/grids/steam/{appid}");
        let resp = self
            .client
            .get(&url)
            .bearer_auth(api_key.trim())
            .send()
            .await
            .map_err(|e| format!("SteamGridDB request failed: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("SteamGridDB HTTP {}", resp.status()));
        }
        let v: Value = resp
            .json()
            .await
            .map_err(|e| format!("SteamGridDB JSON error: {e}"))?;
        let items = v
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .take(12)
                    .filter_map(|g| {
                        Some(SteamGridResult {
                            id: g.get("id").and_then(Value::as_u64)?,
                            url: g.get("url").and_then(Value::as_str)?.to_string(),
                            thumb: g.get("thumb").and_then(Value::as_str)?.to_string(),
                            width: g.get("width").and_then(Value::as_u64).unwrap_or(0) as u32,
                            height: g.get("height").and_then(Value::as_u64).unwrap_or(0) as u32,
                            style: str_field(g, "style"),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(items)
    }
}

fn parse_category_items(node: Option<&Value>) -> Vec<StoreAppSummary> {
    let Some(items) = node.and_then(|n| n.get("items")).and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut seen = std::collections::HashSet::new();
    items
        .iter()
        .filter_map(|item| {
            let appid = item.get("id").and_then(Value::as_u64)? as u32;
            if !seen.insert(appid) {
                return None;
            }
            let name = item.get("name").and_then(Value::as_str)?.to_string();
            let header_image = item
                .get("large_capsule_image")
                .or_else(|| item.get("header_image"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| {
                    format!(
                        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{appid}/header.jpg"
                    )
                });
            Some(StoreAppSummary {
                appid,
                name,
                header_image,
                discounted: item.get("discounted").and_then(Value::as_bool).unwrap_or(false),
                discount_percent: item
                    .get("discount_percent")
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as u32,
                final_price_cents: item.get("final_price").and_then(Value::as_u64),
                original_price_cents: item.get("original_price").and_then(Value::as_u64),
                currency: item
                    .get("currency")
                    .and_then(Value::as_str)
                    .unwrap_or("USD")
                    .to_string(),
                windows: item
                    .get("windows_available")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                mac: item
                    .get("mac_available")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                linux: item
                    .get("linux_available")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        })
        .collect()
}

fn str_field(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn str_array(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn named_array(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.get("description").and_then(Value::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn strip_html(input: &str) -> String {
    static BR_RE: OnceLock<Regex> = OnceLock::new();
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    static WS_RE: OnceLock<Regex> = OnceLock::new();

    let br_re = BR_RE.get_or_init(|| Regex::new(r"(?i)<br\s*/?>|</p>|</li>|</h[1-6]>").unwrap());
    let tag_re = TAG_RE.get_or_init(|| Regex::new(r"<[^>]+>").unwrap());
    let ws_re = WS_RE.get_or_init(|| Regex::new(r"[ \t\r]+").unwrap());

    let with_breaks = br_re.replace_all(input, "\n");
    let no_tags = tag_re.replace_all(&with_breaks, "");
    let decoded = decode_html_entities(&no_tags);
    let collapsed = ws_re.replace_all(&decoded, " ");
    collapsed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn strip_bbcode_and_html(input: &str) -> String {
    static BLOCK_RE: OnceLock<Regex> = OnceLock::new();
    static BULLET_RE: OnceLock<Regex> = OnceLock::new();
    static BBC_RE: OnceLock<Regex> = OnceLock::new();
    static ESC_NEWLINE_RE: OnceLock<Regex> = OnceLock::new();

    let block_re = BLOCK_RE.get_or_init(|| {
        Regex::new(r"(?i)\[/?(?:h[1-6]|p|div|list|olist|quote|code|table|tr|hr|br)\s*\]").unwrap()
    });
    let bullet_re = BULLET_RE.get_or_init(|| Regex::new(r"(?i)\[(?:\*|li)\s*\]").unwrap());
    let bbc_re = BBC_RE.get_or_init(|| Regex::new(r"\[/?[a-zA-Z0-9*=._:/ -]+\]").unwrap());
    // Valve sometimes emits literal `\A`, `\C`, or `\` before newlines inside Steam announcements
    let esc_re = ESC_NEWLINE_RE.get_or_init(|| Regex::new(r"\\+[nrt]?").unwrap());

    let step1 = block_re.replace_all(input, "\n");
    let step2 = bullet_re.replace_all(&step1, "\n• ");
    let step3 = bbc_re.replace_all(&step2, " ");
    let step4 = esc_re.replace_all(&step3, "\n");
    let stripped = strip_html(&step4);
    // Attach orphaned bullet markers (`•\n\nText`) cleanly onto the following line
    let normalized = stripped.replace("•\n\n", "• ").replace("•\n", "• ");
    let lines: Vec<&str> = normalized
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "•")
        .collect();
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let is_heading =
            i > 0 && !line.starts_with('•') && line.len() <= 36 && lines[i - 1].starts_with('•');
        if i > 0 {
            out.push_str(if is_heading { "\n\n" } else { "\n" });
        }
        out.push_str(line);
    }
    out
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&trade;", "™")
        .replace("&reg;", "®")
        .replace("&copy;", "©")
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_html_and_entities_cleanly() {
        let html = "<h2>About</h2><p>Fast &amp; fun!<br/>Try it <b>now</b>.</p>";
        assert_eq!(strip_html(html), "About\n\nFast & fun!\n\nTry it now.");
    }

    #[test]
    fn strips_bbcode_news_text() {
        let txt = "[h2]Patch 1.4[/h2][list][*]Fixed bug[*]Added map[/list][url=https://example.com]Read more[/url] &quot;cool&quot;";
        let cleaned = strip_bbcode_and_html(txt);
        assert!(cleaned.contains("Patch 1.4"));
        assert!(cleaned.contains("• Fixed bug"));
        assert!(cleaned.contains("• Added map"));
        assert!(cleaned.contains("Read more \"cool\""));
    }

    #[test]
    fn encodes_query_strings() {
        assert_eq!(url_encode("half life 2"), "half%20life%202");
        assert_eq!(url_encode("a&b=c"), "a%26b%3Dc");
    }
}
