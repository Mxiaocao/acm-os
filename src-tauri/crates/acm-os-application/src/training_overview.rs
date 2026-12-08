use std::collections::{BTreeMap, HashSet};

use acm_os_domain::LocalDate;
use chrono::{Days, NaiveDate};

use crate::{
    learning_calendar::{LearningCalendarEntry, LearningCalendarPort},
    TodayEntryStatus, TodaySnapshot, TodaySnapshotError, TodaySnapshotPort,
};

pub struct TrainingDay {
    pub date: String,
    pub problem_count: usize,
}

pub struct PlanProgress {
    pub completed: usize,
    pub total: usize,
    pub planned_minutes: u32,
}

pub struct TrainingOverview {
    pub today: String,
    pub plan: Option<PlanProgress>,
    pub week: Vec<TrainingDay>,
    pub reviews: Vec<LearningCalendarEntry>,
}

pub async fn load_training_overview(
    repository: &(impl LearningCalendarPort + TodaySnapshotPort),
    today: LocalDate,
) -> Result<TrainingOverview, TodaySnapshotError> {
    let unavailable = TodaySnapshotError::IntegrityViolation;
    let naive = NaiveDate::parse_from_str(&today.to_iso_string(), "%Y-%m-%d")
        .map_err(|_| unavailable.clone())?;
    let monday = naive
        .checked_sub_days(Days::new(u64::from(today.iso_weekday_number() - 1)))
        .ok_or_else(|| unavailable.clone())?;
    let mut dates = Vec::with_capacity(8);
    for offset in 0..=7 {
        let day = monday
            .checked_add_days(Days::new(offset))
            .ok_or_else(|| unavailable.clone())?;
        dates.push(day.format("%Y-%m-%d").to_string());
    }

    let start = LocalDate::parse_iso(&dates[0]).map_err(|_| unavailable.clone())?;
    let end = LocalDate::parse_iso(&dates[7]).map_err(|_| unavailable)?;
    let entries = repository.load_learning_calendar(start, end, today).await?;
    let plan = repository.load_today_snapshot(today).await?;
    dates.pop();
    Ok(project_overview(
        today.to_iso_string(),
        dates,
        entries,
        plan,
    ))
}

fn project_overview(
    today: String,
    dates: Vec<String>,
    entries: Vec<LearningCalendarEntry>,
    plan: Option<TodaySnapshot>,
) -> TrainingOverview {
    let mut counts = BTreeMap::<String, HashSet<i64>>::new();
    let mut reviews = Vec::new();
    for entry in entries {
        if entry.status == "completed" && entry.date <= today {
            counts
                .entry(entry.date)
                .or_default()
                .insert(entry.problem_id);
        } else if matches!(entry.status.as_str(), "scheduled" | "inProgress")
            && entry.due_date.is_some()
        {
            reviews.push(entry);
        }
    }
    reviews.sort_by(|a, b| {
        a.due_date
            .cmp(&b.due_date)
            .then_with(|| a.problem_id.cmp(&b.problem_id))
    });
    let week = dates
        .into_iter()
        .map(|date| TrainingDay {
            problem_count: counts.get(&date).map_or(0, HashSet::len),
            date,
        })
        .collect();
    let plan = plan.map(|plan| PlanProgress {
        completed: plan
            .entries
            .iter()
            .filter(|entry| entry.status == TodayEntryStatus::Completed)
            .count(),
        total: plan.entries.len(),
        planned_minutes: plan.planned_minutes,
    });
    TrainingOverview {
        today,
        plan,
        week,
        reviews,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn training_overview_counts_unique_problems_per_day_and_keeps_reviews_separate() {
        let event =
            |date: &str, status: &str, kind: &str, due_date: Option<&str>| LearningCalendarEntry {
                date: date.into(),
                problem_id: 10,
                problem_title: "A".into(),
                kind: kind.into(),
                status: status.into(),
                due_date: due_date.map(str::to_owned),
                judgement: None,
            };
        let result = project_overview(
            "2026-12-02".into(),
            ["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03"]
                .map(str::to_owned)
                .to_vec(),
            vec![
                event("2026-11-30", "completed", "library_added", None),
                event("2026-11-30", "completed", "study", None),
                event("2026-12-01", "completed", "study", None),
                event(
                    "2026-12-02",
                    "scheduled",
                    "long_term_review",
                    Some("2026-11-30"),
                ),
                event("2026-12-03", "completed", "study", None),
            ],
            None,
        );
        assert_eq!(
            result
                .week
                .iter()
                .map(|day| day.problem_count)
                .collect::<Vec<_>>(),
            [1, 1, 0, 0]
        );
        assert_eq!(result.reviews.len(), 1);
        assert_eq!(result.reviews[0].due_date.as_deref(), Some("2026-11-30"));
        assert!(result.plan.is_none());
    }
}
