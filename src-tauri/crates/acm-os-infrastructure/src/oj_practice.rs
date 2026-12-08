use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use acm_os_application::oj_practice::{Account, Error, Platform, RatingPoint, Source, SyncBatch};
use serde::{de::DeserializeOwned, Deserialize};
use tokio::sync::Mutex;

const CF_API: &str = "https://codeforces.com/api";
const AT_API: &str = "https://kenkoooo.com/atcoder/atcoder-api/v3";
const LUOGU: &str = "https://www.luogu.com.cn";
const RESPONSE_LIMIT: usize = 24 * 1024 * 1024;
const RATING_HISTORY_TTL: Duration = Duration::from_secs(3600);

struct RatingHistory {
    revision: String,
    fetched: Instant,
    points: Vec<RatingPoint>,
}

pub struct PracticeHttp {
    client: reqwest::Client,
    codeforces: Mutex<Option<tokio::time::Instant>>,
    atcoder_problems: Mutex<Option<tokio::time::Instant>>,
    luogu: Mutex<Option<tokio::time::Instant>>,
    codeforces_ratings: Mutex<Option<RatingHistory>>,
}

impl PracticeHttp {
    pub fn new() -> Result<Self, Error> {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .user_agent("ACM-OS/0.1 oj-accounts")
            .build()
            .map_err(|_| Error::RemoteUnavailable)?;
        Ok(Self {
            client,
            codeforces: Mutex::new(None),
            atcoder_problems: Mutex::new(None),
            luogu: Mutex::new(None),
            codeforces_ratings: Mutex::new(None),
        })
    }

    async fn get(&self, url: &str) -> Result<String, Error> {
        let limit = if url.starts_with(CF_API) {
            Some((&self.codeforces, Duration::from_millis(2100)))
        } else if url.starts_with("https://kenkoooo.com/") {
            Some((&self.atcoder_problems, Duration::from_millis(1150)))
        } else if url.starts_with(LUOGU) {
            Some((&self.luogu, Duration::from_millis(1250)))
        } else {
            None
        };
        if let Some((next, interval)) = limit {
            let mut next = next.lock().await;
            if let Some(earliest) = *next {
                tokio::time::sleep_until(earliest).await;
            }
            *next = Some(tokio::time::Instant::now() + interval);
        }

        let mut response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| Error::RemoteUnavailable)?;
        match response.status().as_u16() {
            200 => (),
            400 if url.starts_with(CF_API) => (),
            404 => return Err(Error::AccountNotFound),
            429 => return Err(Error::RateLimited),
            _ => return Err(Error::RemoteUnavailable),
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| Error::RemoteUnavailable)?
        {
            if bytes.len() + chunk.len() > RESPONSE_LIMIT {
                return Err(Error::InvalidResponse);
            }
            bytes.extend_from_slice(&chunk);
        }
        String::from_utf8(bytes).map_err(|_| Error::InvalidResponse)
    }

    async fn cf<T: DeserializeOwned>(&self, method: &str) -> Result<T, Error> {
        #[derive(Deserialize)]
        struct Envelope<T> {
            status: String,
            comment: Option<String>,
            result: Option<T>,
        }
        let body = self.get(&format!("{CF_API}/{method}")).await?;
        let data: Envelope<T> = parse(&body)?;
        if data.status == "OK" {
            return data.result.ok_or(Error::InvalidResponse);
        }
        let comment = data.comment.unwrap_or_default().to_ascii_lowercase();
        if comment.contains("limit exceeded") {
            Err(Error::RateLimited)
        } else if comment.contains("not found") {
            Err(Error::AccountNotFound)
        } else {
            Err(Error::RemoteUnavailable)
        }
    }

    pub async fn codeforces_rating_history(
        &self,
        account: &Account,
    ) -> Result<Vec<RatingPoint>, Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Rating {
            contest_id: u64,
            contest_name: String,
            handle: String,
            rating_update_time_seconds: i64,
            old_rating: i32,
            new_rating: i32,
        }

        if account.platform != Platform::Codeforces {
            return Err(Error::InvalidAccount);
        }
        let handle = account
            .platform
            .handle(&account.handle)
            .ok_or(Error::InvalidAccount)?;
        {
            let cached = self.codeforces_ratings.lock().await;
            if let Some(history) = cached.as_ref().filter(|history| {
                history.revision == account.revision
                    && history.fetched.elapsed() < RATING_HISTORY_TTL
            }) {
                return Ok(history.points.clone());
            }
        }
        let rows: Vec<Rating> = self.cf(&format!("user.rating?handle={handle}")).await?;
        if rows.iter().any(|row| {
            !row.handle.eq_ignore_ascii_case(&handle)
                || row.contest_id == 0
                || chrono::DateTime::from_timestamp(row.rating_update_time_seconds, 0).is_none()
        }) {
            return Err(Error::InvalidResponse);
        }
        let mut points: Vec<_> = rows
            .into_iter()
            .map(|row| RatingPoint {
                contest_id: row.contest_id,
                contest_name: row.contest_name,
                time: row.rating_update_time_seconds,
                old_rating: row.old_rating,
                rating: row.new_rating,
            })
            .collect();
        points.sort_by_key(|point| (point.time, point.contest_id));
        *self.codeforces_ratings.lock().await = Some(RatingHistory {
            revision: account.revision.clone(),
            fetched: Instant::now(),
            points: points.clone(),
        });
        Ok(points)
    }

    async fn sync_cf(&self, handle: &str, cursor: i64) -> Result<SyncBatch, Error> {
        #[derive(Deserialize)]
        struct Profile {
            handle: String,
            rating: Option<u16>,
        }
        #[derive(Deserialize)]
        struct Submission {
            id: i64,
            verdict: Option<String>,
            problem: CfProblem,
        }
        const PAGE: usize = 1000;
        let profiles: Vec<Profile> = self.cf(&format!("user.info?handles={handle}")).await?;
        let profile = profiles
            .into_iter()
            .next()
            .filter(|p| p.handle.eq_ignore_ascii_case(handle))
            .ok_or(Error::InvalidResponse)?;
        let mut accepted = HashSet::new();
        let mut newest = cursor;
        let mut earliest_pending = i64::MAX;
        let mut oldest_seen = i64::MAX;
        for page in 0..50 {
            let rows: Vec<Submission> = self
                .cf(&format!(
                    "user.status?handle={handle}&from={}&count={PAGE}",
                    1 + page * (PAGE - 25),
                ))
                .await?;
            let mut reached_cursor = false;
            let oldest_in_page = rows.iter().map(|row| row.id).min();
            if oldest_in_page.is_some_and(|id| id <= 0 || id >= oldest_seen) {
                return Err(Error::InvalidResponse);
            }
            if let Some(id) = oldest_in_page {
                oldest_seen = id;
            }
            for row in &rows {
                if row.id <= cursor {
                    reached_cursor = true;
                    continue;
                }
                newest = newest.max(row.id);
                match row.verdict.as_deref() {
                    Some("OK") => {
                        if let Some(key) = row.problem.key() {
                            accepted.insert(key);
                        }
                    }
                    None | Some("TESTING") => earliest_pending = earliest_pending.min(row.id),
                    _ => (),
                }
            }
            if rows.len() < PAGE || reached_cursor {
                return Ok(SyncBatch {
                    handle: profile.handle,
                    rating: profile.rating,
                    cursor: newest.min(earliest_pending - 1),
                    complete: earliest_pending == i64::MAX,
                    accepted,
                });
            }
            // Offset pagination can shift when new submissions arrive during sync.
            // The fixed-size overlap also protects against a small number of removed rows.
        }
        Err(Error::HistoryTooLarge)
    }

    async fn sync_atcoder(&self, handle: &str, cursor: i64) -> Result<SyncBatch, Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Rating {
            is_rated: bool,
            new_rating: u16,
        }
        #[derive(Deserialize)]
        struct Submission {
            epoch_second: i64,
            user_id: String,
            problem_id: String,
            result: String,
        }
        const PAGE: usize = 500;
        // The history endpoint also returns an empty array for an unknown handle.
        self.get(&format!("https://atcoder.jp/users/{handle}"))
            .await?;
        let history: Vec<Rating> = parse(
            &self
                .get(&format!("https://atcoder.jp/users/{handle}/history/json"))
                .await?,
        )?;
        let rating = history
            .iter()
            .rev()
            .find(|row| row.is_rated)
            .map(|row| row.new_rating);
        let mut from = cursor;
        let mut accepted = HashSet::new();
        let mut complete = false;
        for _ in 0..12 {
            let rows: Vec<Submission> = parse(
                &self
                    .get(&format!(
                        "{AT_API}/user/submissions?user={handle}&from_second={from}",
                    ))
                    .await?,
            )?;
            let mut newest = from;
            for row in &rows {
                if !row.user_id.eq_ignore_ascii_case(handle)
                    || row.epoch_second < from
                    || !path_key(&row.problem_id)
                {
                    return Err(Error::InvalidResponse);
                }
                newest = newest.max(row.epoch_second);
                if row.result == "AC" {
                    accepted.insert(row.problem_id.clone());
                }
            }
            if rows.len() < PAGE {
                from = newest;
                complete = true;
                break;
            }
            // Re-read the boundary second so equal timestamps cannot be skipped.
            if newest == from {
                return Err(Error::HistoryTooLarge);
            }
            from = newest;
        }
        Ok(SyncBatch {
            handle: handle.to_owned(),
            rating,
            cursor: from,
            complete,
            accepted,
        })
    }

    async fn sync_luogu(&self, handle: &str) -> Result<SyncBatch, Error> {
        #[derive(Deserialize)]
        struct User {
            uid: u64,
        }
        #[derive(Deserialize)]
        struct Practice {
            user: User,
            passed: Vec<LuoguProblem>,
        }
        let data: Practice =
            luogu_data(&self.get(&format!("{LUOGU}/user/{handle}/practice")).await?)?;
        if data.user.uid.to_string() != handle || data.passed.iter().any(|row| !path_key(&row.pid))
        {
            return Err(Error::InvalidResponse);
        }
        Ok(SyncBatch {
            handle: handle.to_owned(),
            rating: None,
            cursor: 0,
            complete: true,
            accepted: data.passed.into_iter().map(|row| row.pid).collect(),
        })
    }
}

impl Source for PracticeHttp {
    async fn fetch_accepted(
        &self,
        platform: Platform,
        handle: &str,
        cursor: i64,
    ) -> Result<SyncBatch, Error> {
        match platform {
            Platform::Codeforces => self.sync_cf(handle, cursor).await,
            Platform::AtCoder => self.sync_atcoder(handle, cursor).await,
            Platform::Luogu => self.sync_luogu(handle).await,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CfProblem {
    contest_id: Option<u64>,
    index: String,
}

impl CfProblem {
    fn key(&self) -> Option<String> {
        let id = self.contest_id.filter(|id| *id > 0)?;
        path_key(&self.index).then(|| format!("{id}/{}", self.index))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LuoguProblem {
    pid: String,
}

fn path_key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn parse<T: DeserializeOwned>(body: &str) -> Result<T, Error> {
    serde_json::from_str(body).map_err(|_| Error::InvalidResponse)
}

fn luogu_data<T: DeserializeOwned>(body: &str) -> Result<T, Error> {
    #[derive(Deserialize)]
    struct Envelope<T> {
        data: T,
    }
    if body.trim_start().starts_with('{') {
        return parse::<Envelope<T>>(body).map(|entry| entry.data);
    }
    let json = body
        .split("<script")
        .skip(1)
        .find_map(|block| {
            let (tag, content) = block.split_once('>')?;
            if !tag
                .split_whitespace()
                .any(|attr| matches!(attr, "id=\"lentille-context\"" | "id='lentille-context'"))
            {
                return None;
            }
            content.split_once("</script>").map(|(json, _)| json)
        })
        .ok_or(Error::InvalidResponse)?;
    parse::<Envelope<T>>(json).map(|entry| entry.data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oj_practice_luogu_missing_practice_data_is_not_an_empty_success() {
        #[derive(Deserialize)]
        struct Practice {
            passed: Vec<LuoguProblem>,
        }
        for body in [
            r#"<script type="application/json" id="lentille-context">{"data":{"passed":[]}}</script>"#,
            r#"{"data":{"passed":[]}}"#,
        ] {
            assert!(luogu_data::<Practice>(body).unwrap().passed.is_empty());
        }
        assert!(matches!(
            luogu_data::<Practice>(r#"{"data":{"user":{"uid":1}}}"#),
            Err(Error::InvalidResponse)
        ));
    }

    #[tokio::test]
    #[ignore = "contacts public OJ services"]
    async fn real_oj_practice_reads_public_accounts() {
        let source = PracticeHttp::new().unwrap();
        let recent: Vec<serde_json::Value> = source
            .cf("user.status?handle=tourist&from=1&count=100")
            .await
            .unwrap();
        let boundary = recent.last().unwrap()["id"].as_i64().unwrap();
        for (platform, handle, cursor) in [
            (Platform::Codeforces, "tourist", boundary),
            (Platform::AtCoder, "tourist", 1_783_565_205),
            (Platform::Luogu, "213256", 0),
        ] {
            let accepted = source
                .fetch_accepted(platform, handle, cursor)
                .await
                .unwrap_or_else(|error| panic!("{platform:?} account: {error:?}"));
            assert!(!accepted.accepted.is_empty(), "{platform:?}");
        }
    }
}
