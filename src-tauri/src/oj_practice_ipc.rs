use acm_os_application::oj_practice::{self, Account, Error, Platform, Store};
use acm_os_infrastructure::{oj_practice::PracticeHttp, vault_manager::VaultContext};

use crate::vault_ipc::DesktopVaultManager;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    platform: &'static str,
    handle: String,
    rating: Option<u16>,
    complete: bool,
    synced_at: String,
    revision: String,
    accepted_count: u32,
}

impl From<Account> for AccountDto {
    fn from(row: Account) -> Self {
        Self {
            platform: row.platform.code(),
            handle: row.handle,
            rating: row.rating,
            complete: row.complete,
            synced_at: row.synced_at,
            revision: row.revision,
            accepted_count: row.accepted_count,
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyncInput {
    platform: String,
    handle: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisconnectInput {
    platform: String,
    revision: String,
}

fn platform(raw: &str) -> Result<Platform, &'static str> {
    Platform::parse(raw).ok_or("oj_invalid_platform")
}

#[tauri::command]
pub async fn oj_accounts(
    manager: tauri::State<'_, DesktopVaultManager>,
    vault_context: VaultContext,
) -> Result<Vec<AccountDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|error| error.code())?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|error| error.code())?;
    let mut accounts = Vec::new();
    for platform in Platform::ALL {
        if let Some(row) = database
            .inner()
            .account(platform)
            .await
            .map_err(Error::code)?
        {
            accounts.push(row.into());
        }
    }
    Ok(accounts)
}

#[tauri::command]
pub async fn sync_oj_account(
    manager: tauri::State<'_, DesktopVaultManager>,
    source: tauri::State<'_, Result<PracticeHttp, Error>>,
    vault_context: VaultContext,
    input: SyncInput,
) -> Result<AccountDto, &'static str> {
    let platform = platform(&input.platform)?;
    let manager = manager.inner().as_ref().map_err(|error| error.code())?;
    let previous = {
        let database = manager
            .database(&vault_context)
            .await
            .map_err(|error| error.code())?;
        database
            .inner()
            .account(platform)
            .await
            .map_err(Error::code)?
    };
    let source = source.inner().as_ref().map_err(|error| error.code())?;
    let batch = oj_practice::fetch_sync(source, platform, &input.handle, previous.as_ref())
        .await
        .map_err(Error::code)?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|error| error.code())?;
    database
        .inner()
        .save_sync(platform, previous.as_ref(), batch)
        .await
        .map(Into::into)
        .map_err(Error::code)
}

#[tauri::command]
pub async fn disconnect_oj_account(
    manager: tauri::State<'_, DesktopVaultManager>,
    vault_context: VaultContext,
    input: DisconnectInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|error| error.code())?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|error| error.code())?;
    database
        .inner()
        .disconnect(platform(&input.platform)?, &input.revision)
        .await
        .map_err(Error::code)
}
