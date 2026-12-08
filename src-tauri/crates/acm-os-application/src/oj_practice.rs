use std::collections::HashSet;

pub use acm_os_domain::oj_practice::Platform;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub platform: Platform,
    pub handle: String,
    pub rating: Option<u16>,
    pub cursor: i64,
    pub complete: bool,
    pub synced_at: String,
    pub revision: String,
    pub accepted_count: u32,
}

pub struct SyncBatch {
    pub handle: String,
    pub rating: Option<u16>,
    pub cursor: i64,
    pub complete: bool,
    pub accepted: HashSet<String>,
}

#[derive(Clone)]
pub struct RatingPoint {
    pub contest_id: u64,
    pub contest_name: String,
    pub time: i64,
    pub old_rating: i32,
    pub rating: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidAccount,
    AccountNotFound,
    RateLimited,
    RemoteUnavailable,
    InvalidResponse,
    HistoryTooLarge,
    Storage,
    AccountChanged,
}

impl Error {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidAccount => "oj_invalid_account",
            Self::AccountNotFound => "oj_account_not_found",
            Self::RateLimited => "oj_rate_limited",
            Self::RemoteUnavailable => "oj_remote_unavailable",
            Self::InvalidResponse => "oj_invalid_response",
            Self::HistoryTooLarge => "oj_history_too_large",
            Self::Storage => "oj_storage_unavailable",
            Self::AccountChanged => "oj_account_changed",
        }
    }
}

#[allow(async_fn_in_trait)]
pub trait Source {
    async fn fetch_accepted(
        &self,
        platform: Platform,
        handle: &str,
        cursor: i64,
    ) -> Result<SyncBatch, Error>;
}

#[allow(async_fn_in_trait)]
pub trait Store {
    async fn account(&self, platform: Platform) -> Result<Option<Account>, Error>;
    async fn save_sync(
        &self,
        platform: Platform,
        previous: Option<&Account>,
        batch: SyncBatch,
    ) -> Result<Account, Error>;
    async fn disconnect(&self, platform: Platform, revision: &str) -> Result<(), Error>;
}

pub async fn fetch_sync(
    source: &impl Source,
    platform: Platform,
    input: &str,
    previous: Option<&Account>,
) -> Result<SyncBatch, Error> {
    let handle = platform.handle(input).ok_or(Error::InvalidAccount)?;
    let cursor = previous
        .filter(|account| account.handle.eq_ignore_ascii_case(&handle))
        .map_or(0, |account| account.cursor);
    source.fetch_accepted(platform, &handle, cursor).await
}
