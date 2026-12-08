use sqlx::SqlitePool;

use super::StartupRecoveryReason;

pub(super) async fn validate_contract(
    pool: &SqlitePool,
    has_route: bool,
) -> Result<(), StartupRecoveryReason> {
    // Keep validating the historical tables so existing Vaults and backups can open.
    let mut original = include_str!("../../migrations/0040_create_training_plan.sql").split(';');
    let mut staged =
        include_str!("../../migrations/0041_create_training_plan_route.sql").split(';');
    let settings = original.next().unwrap();
    let route = staged.next().unwrap();
    let items = if has_route {
        staged.nth(1).unwrap()
    } else {
        original.next().unwrap()
    };
    let mut tables = vec![
        ("training_plan_settings", settings),
        ("training_plan_items", items),
    ];
    if has_route {
        tables.push(("training_plan_route", route));
    }
    for (table, definition) in tables {
        let actual: String =
            sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1")
                .bind(table)
                .fetch_one(pool)
                .await
                .map_err(|_| StartupRecoveryReason::IntegrityCheckFailed)?;
        if super::normalize_schema_sql(&actual) != super::normalize_schema_sql(definition) {
            return Err(StartupRecoveryReason::IntegrityCheckFailed);
        }
    }
    Ok(())
}
