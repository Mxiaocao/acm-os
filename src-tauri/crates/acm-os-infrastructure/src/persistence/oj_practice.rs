use acm_os_application::oj_practice::{Account, Error, Platform, Store, SyncBatch};
use sqlx::{SqliteConnection, SqlitePool};

use super::{DatabaseRuntime, StartupRecoveryReason};

async fn account(
    connection: &mut SqliteConnection,
    platform: Platform,
) -> Result<Option<Account>, Error> {
    let row: Option<(String, Option<u16>, i64, bool, String, String, u32)> = sqlx::query_as(
        "SELECT handle, rating, cursor, complete, synced_at, revision,
            (SELECT COUNT(*) FROM oj_accepted_problems WHERE platform = ?1)
         FROM oj_accounts WHERE platform = ?1",
    )
    .bind(platform.code())
    .fetch_optional(connection)
    .await
    .map_err(|_| Error::Storage)?;
    Ok(row.map(
        |(handle, rating, cursor, complete, synced_at, revision, accepted_count)| Account {
            platform,
            handle,
            rating,
            cursor,
            complete,
            synced_at,
            revision,
            accepted_count,
        },
    ))
}

impl Store for DatabaseRuntime {
    async fn account(&self, platform: Platform) -> Result<Option<Account>, Error> {
        let mut connection = self
            .pool()
            .map_err(|_| Error::Storage)?
            .acquire()
            .await
            .map_err(|_| Error::Storage)?;
        account(&mut connection, platform).await
    }

    async fn save_sync(
        &self,
        platform: Platform,
        previous: Option<&Account>,
        batch: SyncBatch,
    ) -> Result<Account, Error> {
        let mut transaction = self
            .pool()
            .map_err(|_| Error::Storage)?
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(|_| Error::Storage)?;
        let current = account(&mut transaction, platform).await?;
        if current.as_ref().map(|row| &row.revision) != previous.map(|row| &row.revision) {
            return Err(Error::AccountChanged);
        }
        let same_handle = current
            .as_ref()
            .is_some_and(|row| row.handle.eq_ignore_ascii_case(&batch.handle));
        if platform == Platform::Luogu || !same_handle {
            sqlx::query("DELETE FROM oj_accepted_problems WHERE platform = ?1")
                .bind(platform.code())
                .execute(&mut *transaction)
                .await
                .map_err(|_| Error::Storage)?;
        }
        let revision = uuid::Uuid::now_v7().to_string();
        sqlx::query(
            "INSERT INTO oj_accounts (platform, handle, rating, cursor, complete, synced_at, revision)
             VALUES (?1, ?2, ?3, ?4, ?5, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), ?6)
             ON CONFLICT(platform) DO UPDATE SET handle = excluded.handle, rating = excluded.rating,
             cursor = excluded.cursor, complete = excluded.complete, synced_at = excluded.synced_at,
             revision = excluded.revision",
        ).bind(platform.code()).bind(&batch.handle).bind(batch.rating).bind(batch.cursor)
            .bind(batch.complete).bind(&revision).execute(&mut *transaction).await.map_err(|_| Error::Storage)?;

        let keys: Vec<_> = batch.accepted.iter().collect();
        for chunk in keys.chunks(300) {
            let mut query = sqlx::QueryBuilder::new(
                "INSERT INTO oj_accepted_problems (platform, problem_key) ",
            );
            query.push_values(chunk, |mut row, key| {
                row.push_bind(platform.code()).push_bind(key.as_str());
            });
            query.push(" ON CONFLICT(platform, problem_key) DO NOTHING");
            query
                .build()
                .execute(&mut *transaction)
                .await
                .map_err(|_| Error::Storage)?;
        }
        let saved = account(&mut transaction, platform)
            .await?
            .ok_or(Error::Storage)?;
        transaction.commit().await.map_err(|_| Error::Storage)?;
        Ok(saved)
    }

    async fn disconnect(&self, platform: Platform, revision: &str) -> Result<(), Error> {
        let mut tx = self
            .pool()
            .map_err(|_| Error::Storage)?
            .begin()
            .await
            .map_err(|_| Error::Storage)?;
        let deleted = sqlx::query("DELETE FROM oj_accounts WHERE platform = ?1 AND revision = ?2")
            .bind(platform.code())
            .bind(revision)
            .execute(&mut *tx)
            .await
            .map_err(|_| Error::Storage)?;
        if deleted.rows_affected() == 0 {
            return Err(Error::AccountChanged);
        }
        tx.commit().await.map_err(|_| Error::Storage)
    }
}

pub(super) async fn validate_contract(pool: &SqlitePool) -> Result<(), StartupRecoveryReason> {
    let mut definitions = include_str!("../../migrations/0039_create_oj_practice.sql").split(';');
    for (table, columns) in [
        (
            "oj_accounts",
            &[
                "platform",
                "handle",
                "rating",
                "cursor",
                "complete",
                "synced_at",
                "revision",
            ][..],
        ),
        ("oj_accepted_problems", &["platform", "problem_key"][..]),
    ] {
        super::validate_table_columns(pool, table, columns).await?;
        let actual: String =
            sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1")
                .bind(table)
                .fetch_one(pool)
                .await
                .map_err(|_| StartupRecoveryReason::IntegrityCheckFailed)?;
        let expected = definitions
            .next()
            .ok_or(StartupRecoveryReason::IntegrityCheckFailed)?;
        if super::normalize_schema_sql(&actual) != super::normalize_schema_sql(expected) {
            return Err(StartupRecoveryReason::IntegrityCheckFailed);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use acm_os_application::{
        single_problem::{SingleProblemDraft, SingleProblemPort},
        StartupGateStatus,
    };

    fn batch(handle: &str, keys: &[&str], cursor: i64) -> SyncBatch {
        SyncBatch {
            handle: handle.into(),
            rating: None,
            cursor,
            complete: true,
            accepted: keys.iter().map(|key| (*key).to_owned()).collect(),
        }
    }

    #[tokio::test]
    async fn oj_practice_migrates_persists_and_isolates_accepted_problems() {
        let directory = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let database = super::super::start_database(directory.path()).await;
        let local = SingleProblemDraft::manual(
            "Local AtCoder problem",
            "https://atcoder.jp/contests/abc123/tasks/abc123_b?lang=en",
            "018f0d8e-4a5b-7c6d-8e9f-0123456789ab",
            None,
            "fixture",
        )
        .unwrap();
        database.import_single_problem(&local).await.unwrap();
        let pool = database.pool().unwrap();
        sqlx::raw_sql("ALTER TABLE contests DROP COLUMN archive_year_id; DROP TABLE oj_accepted_problems; DROP TABLE oj_accounts;
            DELETE FROM _sqlx_migrations WHERE version >= 39; UPDATE app_metadata SET schema_generation = 38;")
            .execute(pool).await.unwrap();
        super::super::validate_schema_contract(pool, 38)
            .await
            .unwrap();
        pool.close().await;
        drop(database);

        let database = super::super::start_database(directory.path()).await;
        assert_eq!(
            database.status(),
            &StartupGateStatus::Ready { schema_version: 43 }
        );
        let at = Platform::AtCoder;
        let lg = Platform::Luogu;
        assert!(database.account(at).await.unwrap().is_none());
        let first = database
            .save_sync(at, None, batch("Taro", &["abc123_a"], 10))
            .await
            .unwrap();
        let second = database
            .save_sync(
                at,
                Some(&first),
                batch("taro", &["abc123_a", "abc124_a"], 15),
            )
            .await
            .unwrap();
        assert_eq!(second.accepted_count, 2);
        assert_eq!(
            database
                .save_sync(at, Some(&first), batch("Late", &["abc222_a"], 20))
                .await,
            Err(Error::AccountChanged)
        );
        assert_eq!(
            database
                .save_sync(at, Some(&second), batch("Wrong", &[""], 20))
                .await,
            Err(Error::Storage)
        );
        assert_eq!(database.account(at).await.unwrap().as_ref(), Some(&second));
        let first_lg = database
            .save_sync(lg, None, batch("18", &["P1000", "P1001"], 0))
            .await
            .unwrap();
        let second_lg = database
            .save_sync(lg, Some(&first_lg), batch("18", &["P1001"], 0))
            .await
            .unwrap();
        assert_eq!(second_lg.accepted_count, 1);
        let other_database = super::super::start_database(other.path()).await;
        assert!(other_database.account(at).await.unwrap().is_none());
        database.pool().unwrap().close().await;
        drop(database);

        let database = super::super::start_database(directory.path()).await;
        assert_eq!(database.account(at).await.unwrap().as_ref(), Some(&second));
        let replacement = database
            .save_sync(at, Some(&second), batch("New", &["abc777_a"], 10))
            .await
            .unwrap();
        assert_eq!(replacement.accepted_count, 1);
        database
            .disconnect(at, &replacement.revision)
            .await
            .unwrap();
        assert!(database.account(at).await.unwrap().is_none());
        let pool = database.pool().unwrap();
        let library_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM problem_library_items")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(library_count, 1);
    }
}
