use acm_os_application::{
    oj_practice::{Error, Platform, Store},
    training_overview::load_training_overview,
};
use acm_os_infrastructure::{oj_practice::PracticeHttp, vault_manager::VaultContext};

use crate::vault_ipc::DesktopVaultManager;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainingOverviewDto {
    today: String,
    plan: Option<PlanDto>,
    week: Vec<TrainingDayDto>,
    review_count: usize,
    reviews: Vec<ReviewDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PlanDto {
    completed: usize,
    total: usize,
    planned_minutes: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TrainingDayDto {
    date: String,
    problem_count: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ReviewDto {
    problem_id: String,
    title: String,
    due_date: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingPointDto {
    contest_id: u64,
    contest_name: String,
    time: i64,
    old_rating: i32,
    rating: i32,
}

#[tauri::command]
pub async fn training_overview(
    manager: tauri::State<'_, DesktopVaultManager>,
    vault_context: VaultContext,
) -> Result<TrainingOverviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|error| error.code())?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|error| error.code())?;
    let today = crate::ipc::command_local_date().map_err(|_| "local_calendar_unavailable")?;
    let view = load_training_overview(database.inner(), today)
        .await
        .map_err(|_| "training_overview_unavailable")?;
    Ok(TrainingOverviewDto {
        today: view.today,
        plan: view.plan.map(|plan| PlanDto {
            completed: plan.completed,
            total: plan.total,
            planned_minutes: plan.planned_minutes,
        }),
        week: view
            .week
            .into_iter()
            .map(|day| TrainingDayDto {
                date: day.date,
                problem_count: day.problem_count,
            })
            .collect(),
        review_count: view.reviews.len(),
        reviews: view
            .reviews
            .into_iter()
            .take(3)
            .filter_map(|review| {
                Some(ReviewDto {
                    problem_id: review.problem_id.to_string(),
                    title: review.problem_title,
                    due_date: review.due_date?,
                })
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn codeforces_rating_history(
    manager: tauri::State<'_, DesktopVaultManager>,
    source: tauri::State<'_, Result<PracticeHttp, Error>>,
    vault_context: VaultContext,
) -> Result<Vec<RatingPointDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|error| error.code())?;
    let account = {
        let database = manager
            .database(&vault_context)
            .await
            .map_err(|error| error.code())?;
        database
            .inner()
            .account(Platform::Codeforces)
            .await
            .map_err(Error::code)?
            .ok_or("oj_account_not_found")?
    };
    let source = source.inner().as_ref().map_err(|error| error.code())?;
    let points = source
        .codeforces_rating_history(&account)
        .await
        .map_err(Error::code)?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|error| error.code())?;
    let current = database
        .inner()
        .account(Platform::Codeforces)
        .await
        .map_err(Error::code)?;
    if current.as_ref().map(|row| &row.revision) != Some(&account.revision) {
        return Err(Error::AccountChanged.code());
    }
    Ok(points
        .into_iter()
        .map(|point| RatingPointDto {
            contest_id: point.contest_id,
            contest_name: point.contest_name,
            time: point.time,
            old_rating: point.old_rating,
            rating: point.rating,
        })
        .collect())
}
