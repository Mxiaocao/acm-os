#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundationStatusDto {
    status: &'static str,
    core: &'static str,
}

#[tauri::command]
pub fn foundation_status() -> FoundationStatusDto {
    let result = acm_os_application::foundation_status();

    FoundationStatusDto {
        status: result.status,
        core: result.core,
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardActivationStateDto {
    active: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardAccountSummaryDto {
    xp: i64,
    coin: i64,
    level: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomRewardSummaryDto {
    custom_reward_id: String,
    name: String,
    coin_cost: i64,
    status: &'static str,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RedemptionHistoryItemDto {
    redemption_id: String,
    custom_reward_id: String,
    reward_name: String,
    coin_cost_paid: i64,
    redeemed_at_utc: String,
    refund_id: Option<String>,
    refunded_at_utc: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomRewardInput {
    name: String,
    coin_cost: i64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCustomRewardInput {
    custom_reward_id: String,
    name: String,
    coin_cost: i64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveCustomRewardInput {
    custom_reward_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedeemCustomRewardInput {
    redemption_id: String,
    custom_reward_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundCustomRewardInput {
    refund_id: String,
    redemption_id: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RedemptionResultDto {
    disposition: &'static str,
    redemption_id: String,
    custom_reward_id: String,
    coin_cost_paid: i64,
    redeemed_at_utc: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundResultDto {
    disposition: &'static str,
    refund_id: String,
    redemption_id: String,
    refunded_at_utc: String,
}

fn custom_reward_status(status: acm_os_application::CustomRewardStatus) -> &'static str {
    match status {
        acm_os_application::CustomRewardStatus::Active => "active",
        acm_os_application::CustomRewardStatus::Archived => "archived",
    }
}

fn custom_reward_summary_dto(
    value: acm_os_application::CustomRewardSummary,
) -> CustomRewardSummaryDto {
    CustomRewardSummaryDto {
        custom_reward_id: value.custom_reward_id,
        name: value.name,
        coin_cost: value.coin_cost,
        status: custom_reward_status(value.status),
    }
}

fn reward_account_summary_dto(
    value: acm_os_application::RewardAccountSummary,
) -> RewardAccountSummaryDto {
    RewardAccountSummaryDto {
        xp: value.xp_balance,
        coin: value.coin_balance,
        level: value.level,
    }
}

fn redemption_history_item_dto(
    value: acm_os_application::RedemptionHistoryItem,
) -> RedemptionHistoryItemDto {
    RedemptionHistoryItemDto {
        redemption_id: value.redemption_id,
        custom_reward_id: value.custom_reward_id,
        reward_name: value.reward_name,
        coin_cost_paid: value.coin_cost_paid,
        redeemed_at_utc: value.redeemed_at_utc,
        refund_id: value.refund_id,
        refunded_at_utc: value.refunded_at_utc,
    }
}

fn redemption_disposition(value: acm_os_application::RedemptionDisposition) -> &'static str {
    match value {
        acm_os_application::RedemptionDisposition::Processed => "processed",
        acm_os_application::RedemptionDisposition::AlreadyProcessed => "alreadyProcessed",
    }
}

fn refund_disposition(value: acm_os_application::RefundDisposition) -> &'static str {
    match value {
        acm_os_application::RefundDisposition::Processed => "processed",
        acm_os_application::RefundDisposition::AlreadyProcessed => "alreadyProcessed",
        acm_os_application::RefundDisposition::AlreadyRefunded => "alreadyRefunded",
    }
}

fn redemption_result_dto(value: acm_os_application::RedemptionResult) -> RedemptionResultDto {
    RedemptionResultDto {
        disposition: redemption_disposition(value.disposition),
        redemption_id: value.redemption_id,
        custom_reward_id: value.custom_reward_id,
        coin_cost_paid: value.coin_cost_paid,
        redeemed_at_utc: value.redeemed_at_utc,
    }
}

fn refund_result_dto(value: acm_os_application::RefundResult) -> RefundResultDto {
    RefundResultDto {
        disposition: refund_disposition(value.disposition),
        refund_id: value.refund_id,
        redemption_id: value.redemption_id,
        refunded_at_utc: value.refunded_at_utc,
    }
}

fn validate_reward_intent_id(value: &str) -> Result<(), &'static str> {
    (value.len() == 36).then_some(()).ok_or("invalid_identity")
}

#[tauri::command]
pub async fn reward_activation_state(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<RewardActivationStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::reward_activation_state(database.inner())
        .await
        .map(|active| RewardActivationStateDto { active })
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn reward_account_summary(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<RewardAccountSummaryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::load_reward_account(database.inner())
        .await
        .map(reward_account_summary_dto)
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn list_custom_rewards(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<CustomRewardSummaryDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::list_custom_rewards(database.inner())
        .await
        .map(|values| values.into_iter().map(custom_reward_summary_dto).collect())
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn reward_redemption_history(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<RedemptionHistoryItemDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::list_redemption_history(database.inner())
        .await
        .map(|values| {
            values
                .into_iter()
                .map(redemption_history_item_dto)
                .collect()
        })
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn activate_reward(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::activate_reward(database.inner())
        .await
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn create_custom_reward(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CreateCustomRewardInput,
) -> Result<CustomRewardSummaryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_custom_reward(database.inner(), &input.name, input.coin_cost)
        .await
        .map(custom_reward_summary_dto)
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn update_custom_reward(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: UpdateCustomRewardInput,
) -> Result<CustomRewardSummaryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::update_custom_reward(
        database.inner(),
        &input.custom_reward_id,
        &input.name,
        input.coin_cost,
    )
    .await
    .map(custom_reward_summary_dto)
    .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn archive_custom_reward(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ArchiveCustomRewardInput,
) -> Result<CustomRewardSummaryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::archive_custom_reward(database.inner(), &input.custom_reward_id)
        .await
        .map(custom_reward_summary_dto)
        .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn redeem_custom_reward(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: RedeemCustomRewardInput,
) -> Result<RedemptionResultDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    validate_reward_intent_id(&input.redemption_id)?;
    acm_os_application::redeem_custom_reward(
        database.inner(),
        &input.redemption_id,
        &input.custom_reward_id,
    )
    .await
    .map(redemption_result_dto)
    .map_err(acm_os_application::RewardError::code)
}

#[tauri::command]
pub async fn refund_custom_reward(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: RefundCustomRewardInput,
) -> Result<RefundResultDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    validate_reward_intent_id(&input.refund_id)?;
    validate_reward_intent_id(&input.redemption_id)?;
    acm_os_application::refund_custom_reward(
        database.inner(),
        &input.refund_id,
        &input.redemption_id,
    )
    .await
    .map(refund_result_dto)
    .map_err(acm_os_application::RewardError::code)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemHealthSnapshotDto {
    startup_state: &'static str,
    schema_version: Option<i64>,
    pending_critical_operation_count: u64,
    backup_file_count: u64,
    pending_restore_intent: bool,
    rollback_integrity_verified: Option<bool>,
}

#[tauri::command]
pub async fn system_health_snapshot(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<SystemHealthSnapshotDto, ()> {
    let manager = manager.inner().as_ref().map_err(|_| ())?;
    let database = manager.database(&vault_context).await.map_err(|_| ())?;
    let (startup_state, schema_version) = match database.status() {
        acm_os_application::StartupGateStatus::Ready { schema_version } => {
            ("ready", Some(*schema_version))
        }
        acm_os_application::StartupGateStatus::RecoveryRequired { .. } => {
            ("recoveryRequired", None)
        }
    };
    let health = database.system_health_snapshot().await.map_err(|_| ())?;
    Ok(SystemHealthSnapshotDto {
        startup_state,
        schema_version,
        pending_critical_operation_count: health.pending_critical_operation_count,
        backup_file_count: health.backup_file_count,
        pending_restore_intent: health.pending_restore_intent,
        rollback_integrity_verified: health.rollback_integrity_verified,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestShelfItemDto {
    contest_id: u64,
    title: String,
    archive_year: Option<u32>,
    placements: Vec<ContestLibraryPlacementDto>,
    import_status: &'static str,
    problem_count: u32,
    missing_snapshot_count: u32,
    archived: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryFamilyDto {
    family_id: i64,
    display_name: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibrarySeriesDto {
    series_id: i64,
    family_id: i64,
    display_name: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryYearDto {
    year_id: i64,
    value: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryPlacementDto {
    placement_id: i64,
    family_id: i64,
    family_name: String,
    series_id: Option<i64>,
    series_name: Option<String>,
    year_id: Option<i64>,
    year: Option<u32>,
    ordinal: Option<u32>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ContestLibrarySeriesFilterDto {
    Any,
    Exact {
        #[serde(rename = "seriesId")]
        series_id: i64,
    },
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ContestLibraryYearFilterDto {
    Any,
    Exact {
        #[serde(rename = "yearId")]
        year_id: i64,
    },
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ContestLibraryScopeDto {
    All,
    Family {
        #[serde(rename = "familyId")]
        family_id: i64,
        series: ContestLibrarySeriesFilterDto,
        year: ContestLibraryYearFilterDto,
    },
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContestLibraryArchiveFilterDto {
    All,
    Active,
    Archived,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryFamilyInput {
    display_name: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryFamilyRenameInput {
    family_id: i64,
    display_name: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryFamilyDeleteInput {
    family_id: i64,
    replacement_family_id: Option<i64>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryFamilyIdInput {
    family_id: i64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibrarySeriesInput {
    family_id: i64,
    display_name: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibrarySeriesRenameInput {
    series_id: i64,
    display_name: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibrarySeriesDeleteInput {
    series_id: i64,
    replacement_series_id: Option<i64>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryYearsInput {
    family_id: i64,
    series: ContestLibrarySeriesFilterDto,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryYearInput {
    value: u32,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryYearRenameInput {
    year_id: i64,
    value: u32,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryYearDeleteInput {
    year_id: i64,
    replacement_year_id: Option<i64>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryPlacementInput {
    contest_id: u64,
    family_id: i64,
    series_id: Option<i64>,
    year_id: Option<i64>,
    ordinal: Option<u32>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryPlacementUpdateInput {
    placement_id: i64,
    family_id: i64,
    series_id: Option<i64>,
    year_id: Option<i64>,
    ordinal: Option<u32>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryPlacementRemoveInput {
    placement_id: i64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestLibraryListInput {
    scope: ContestLibraryScopeDto,
    archive: ContestLibraryArchiveFilterDto,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestDetailInput {
    contest_id: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestDetailDto {
    contest_id: u64,
    title: String,
    source_url: String,
    contest_date: Option<String>,
    archive_year: Option<u32>,
    import_status: &'static str,
    facts_status: &'static str,
    problems: Vec<ContestProblemDetailItemDto>,
    corrections: Vec<ContestCorrectionEventDto>,
    ai_analysis: Option<ContestAiAnalysisDto>,
    archived: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestDeletePreviewDto {
    contest_title: String,
    relationship_count: u32,
    cleanup_problem_count: u32,
    preserved_problem_count: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestAiAnalysisDto {
    raw_text: String,
    parse_status: &'static str,
    parsed_projection_json: String,
    updated_at_utc: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestCorrectionEventDto {
    correction_id: String,
    problem_index: String,
    field: &'static str,
    old_value: String,
    new_value: String,
    corrected_at_utc: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestProblemDetailItemDto {
    contest_id: u64,
    index: String,
    title: String,
    rating: Option<u32>,
    has_statement_snapshot: bool,
    identity_type: &'static str,
    final_contest_result: Option<&'static str>,
    upsolve_decision: &'static str,
    live_learning_status: &'static str,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteContestFactsInput {
    contest_id: u64,
    problems: Vec<ContestProblemFactInputDto>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestProblemFactInputDto {
    index: String,
    final_contest_result: String,
    upsolve_decision: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrectContestProblemFactsInput {
    contest_id: u64,
    index: String,
    final_contest_result: String,
    upsolve_decision: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestAiAnalysisInput {
    contest_id: u64,
    raw_text: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestAiAnalysisPreviewDto {
    raw_text: String,
    parse_status: &'static str,
    parsed_projection_json: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LightweightProblemItemDto {
    imported_at_utc: Option<String>,
    statement_html: Option<String>,
    contest_id: u64,
    index: String,
    title: String,
    rating: Option<u32>,
    has_statement_snapshot: bool,
    identity_type: &'static str,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightweightProblemDetailInput {
    contest_id: u64,
    index: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalProblemDetailInput {
    problem_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RebindPersonalNoteInput {
    contest_id: u64,
    index: String,
    vault_relative_path: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeNodeInput {
    knowledge_node_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeSearchInput {
    query: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeUnderstandingInput {
    knowledge_node_id: String,
    level: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeCandidateRegisterInput {
    contest_id: u64,
    index: String,
    fingerprint: String,
    target_ref: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalKnowledgeCandidateRegisterInput {
    problem_id: String,
    fingerprint: String,
    target_ref: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeCandidateDispositionInput {
    contest_id: u64,
    index: String,
    fingerprint: String,
    disposition: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeCandidateAcceptInput {
    contest_id: u64,
    index: String,
    fingerprint: String,
    knowledge_node_id: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedKnowledgeCandidateDto {
    knowledge_node_id: String,
    target_ref: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeCandidateDto {
    contest_id: u64,
    problem_index: String,
    fingerprint: String,
    target_ref: String,
    disposition: &'static str,
    knowledge_node_id: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalKnowledgeCandidateDto {
    problem_id: String,
    fingerprint: String,
    target_ref: String,
    disposition: &'static str,
    knowledge_node_id: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeNodeDto {
    knowledge_node_id: String,
    display_name: String,
    vault_relative_path: String,
    content_digest: String,
    location_state: &'static str,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeIndexDto {
    nodes: Vec<KnowledgeNodeDto>,
    location_anomalies: Vec<KnowledgeNodeDto>,
    identity_conflicts: Vec<KnowledgeIdentityConflictDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeIdentityConflictDto {
    historical_knowledge_node_id: String,
    display_name: String,
    candidate_vault_relative_path: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeRelocationCandidateDto {
    vault_relative_path: String,
    occupied: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RebindKnowledgeNodeInput {
    knowledge_node_id: String,
    vault_relative_path: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveKnowledgeIdentityConflictInput {
    historical_knowledge_node_id: String,
    candidate_vault_relative_path: String,
    restore_old_identity: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeUnderstandingDto {
    knowledge_node_id: String,
    current: &'static str,
    historical_highest: &'static str,
    first_reached_highest_on: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedKnowledgeProblemDto {
    problem_id: String,
    title: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeDetailDto {
    node: KnowledgeNodeDto,
    understanding: Option<KnowledgeUnderstandingDto>,
    incoming: Vec<KnowledgeNodeDto>,
    outgoing: Vec<KnowledgeNodeDto>,
    related_problems: Vec<RelatedKnowledgeProblemDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeReevaluationSuggestionDto {
    knowledge_node_id: String,
    should_suggest: bool,
    qualifying_problem_count: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LightweightProblemDetailDto {
    contest_id: u64,
    index: String,
    title: String,
    rating: Option<u32>,
    source_url: String,
    statement: StatementReadStateDto,
    identity_type: &'static str,
    personal_note: Option<PersonalNoteBindingDto>,
    lifecycle: ProblemLifecycleStateDto,
    review_action: Option<&'static str>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalProblemDetailDto {
    problem_id: String,
    title: String,
    rating: Option<u32>,
    source_url: String,
    statement: StatementReadStateDto,
    identity_type: &'static str,
    personal_note: Option<PersonalNoteBindingDto>,
    lifecycle: ProblemLifecycleStateDto,
    review_action: Option<&'static str>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemLifecycleStateDto {
    learning_status: &'static str,
    learning_status_since_utc: String,
    next_review_due_local_date: Option<String>,
    available_actions: Vec<&'static str>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayLoadInput {
    budget_minutes: Option<u32>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayReorderInput {
    plan_id: String,
    ordered_entry_ids: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayDoneInput {
    plan_id: String,
    entry_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayReplanInput {
    budget_minutes: u32,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyAcmBudgetDto {
    monday: Option<u32>,
    tuesday: Option<u32>,
    wednesday: Option<u32>,
    thursday: Option<u32>,
    friday: Option<u32>,
    saturday: Option<u32>,
    sunday: Option<u32>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayAcceptSuggestionInput {
    preview: TodayExtraSuggestionsPreviewDto,
    problem_id: String,
}

#[cfg(feature = "desktop-e2e")]
pub(crate) fn command_local_date() -> Result<acm_os_domain::LocalDate, ()> {
    let path = std::env::var_os("ACM_OS_E2E_DATE_FILE").ok_or(())?;
    let value = std::fs::read_to_string(path).map_err(|_| ())?;
    acm_os_domain::LocalDate::parse_iso(value.trim()).map_err(|_| ())
}

#[cfg(not(feature = "desktop-e2e"))]
pub(crate) fn command_local_date() -> Result<acm_os_domain::LocalDate, ()> {
    acm_os_infrastructure::current_local_date()
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayEntryDto {
    entry_id: String,
    problem_id: String,
    problem_title: String,
    problem_rating: Option<u32>,
    review_attempt_id: Option<String>,
    lane: String,
    reason: String,
    planning_cost_minutes: u32,
    position: u32,
    origin: String,
    status: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodaySnapshotDto {
    plan_id: String,
    local_date: String,
    budget_minutes: u32,
    planned_minutes: u32,
    over_budget_minutes: u32,
    review_only_streak: u8,
    entries: Vec<TodayEntryDto>,
}

#[cfg(feature = "desktop-e2e")]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopE2eContextDto {
    vault: String,
    problems: String,
    knowledge: String,
    phase: String,
}

#[cfg(feature = "desktop-e2e")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopE2eDateInput {
    local_date: String,
}

#[cfg(feature = "desktop-e2e")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopE2eResultInput {
    result: String,
}

#[cfg(feature = "desktop-e2e")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopE2eStageInput {
    stage: String,
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
pub fn desktop_e2e_context() -> Result<DesktopE2eContextDto, &'static str> {
    let root = std::env::var_os("ACM_OS_E2E_ROOT")
        .map(std::path::PathBuf::from)
        .ok_or("desktop_e2e_unavailable")?;
    let vault = root.parent().unwrap_or(&root).join("vault");
    Ok(DesktopE2eContextDto {
        vault: vault.to_string_lossy().into_owned(),
        problems: vault.join("Problems").to_string_lossy().into_owned(),
        knowledge: vault.join("Knowledge").to_string_lossy().into_owned(),
        phase: std::env::var("ACM_OS_E2E_PHASE").unwrap_or_else(|_| "initial".to_owned()),
    })
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
pub fn desktop_e2e_set_date(input: DesktopE2eDateInput) -> Result<(), &'static str> {
    acm_os_domain::LocalDate::parse_iso(&input.local_date)
        .map_err(|_| "invalid_desktop_e2e_date")?;
    let path = std::env::var_os("ACM_OS_E2E_DATE_FILE").ok_or("desktop_e2e_unavailable")?;
    std::fs::write(path, format!("{}\n", input.local_date)).map_err(|_| "desktop_e2e_write_failed")
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
pub fn desktop_e2e_finish(input: DesktopE2eResultInput) -> Result<(), &'static str> {
    let root = std::env::var_os("ACM_OS_E2E_ROOT")
        .map(std::path::PathBuf::from)
        .ok_or("desktop_e2e_unavailable")?;
    std::fs::write(root.join("desktop-e2e-result.txt"), input.result)
        .map_err(|_| "desktop_e2e_write_failed")
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
pub fn desktop_e2e_exit() {
    std::process::exit(0);
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
pub fn desktop_e2e_log(input: DesktopE2eStageInput) -> Result<(), &'static str> {
    let root = std::env::var_os("ACM_OS_E2E_ROOT")
        .map(std::path::PathBuf::from)
        .ok_or("desktop_e2e_unavailable")?;
    std::fs::write(root.join("desktop-e2e-stage.txt"), input.stage)
        .map_err(|_| "desktop_e2e_write_failed")
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayReplanEntryDto {
    existing_entry_id: Option<String>,
    problem_id: String,
    review_attempt_id: Option<String>,
    lane: String,
    reason: String,
    planning_cost_minutes: u32,
    origin: String,
    status: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayReplanPreviewDto {
    expected_snapshot: TodaySnapshotDto,
    proposed_budget_minutes: u32,
    proposed_planned_minutes: u32,
    proposed_over_budget_minutes: u32,
    proposed_review_only_streak: u8,
    entries: Vec<TodayReplanEntryDto>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayExtraSuggestionDto {
    problem_id: String,
    problem_title: String,
    problem_rating: Option<u32>,
    review_attempt_id: Option<String>,
    lane: String,
    reason: String,
    planning_cost_minutes: u32,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayExtraSuggestionsPreviewDto {
    expected_snapshot: TodaySnapshotDto,
    remaining_budget_minutes: u32,
    suggestions: Vec<TodayExtraSuggestionDto>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemLifecycleCommandInput {
    contest_id: u64,
    index: String,
    action: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalProblemLifecycleCommandInput {
    problem_id: String,
    action: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalProblemIdInput {
    problem_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalRebindPersonalNoteInput {
    problem_id: String,
    vault_relative_path: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalMasteryEvidenceInput {
    problem_id: String,
    evidence: ProblemMasteryEvidenceDto,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFocusInput {
    attempt_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealReviewHelpInput {
    attempt_id: String,
    level: u8,
    impact_acknowledged: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteReviewInput {
    attempt_id: String,
    final_ac: bool,
    first_submission_result: String,
    first_submission_other: Option<String>,
    final_result: String,
    final_result_other: Option<String>,
    total_submissions: u32,
    idea_independent: bool,
    implementation_independent: bool,
    debug_independence: String,
    external_help: String,
    failure_reasons: Vec<ReviewFailureReasonInput>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFailureReasonInput {
    code: String,
    other_text: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoidReviewInput {
    attempt_id: String,
    reason: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewAttemptDto {
    attempt_id: String,
    contest_id: u64,
    index: String,
    attempt_type: &'static str,
    scheduled_due_local_date: String,
    started_early: bool,
    judgement_rule_version: u32,
    started_at_utc: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalReviewAttemptDto {
    attempt_id: String,
    problem_id: String,
    attempt_type: &'static str,
    scheduled_due_local_date: String,
    started_early: bool,
    judgement_rule_version: u32,
    started_at_utc: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFocusDto {
    attempt: CanonicalReviewAttemptDto,
    title: String,
    source_url: String,
    statement_sanitized_html: String,
    statement_assets: Vec<LocalStatementAssetDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewHelpItemDto {
    level: u8,
    consequence: &'static str,
    available: bool,
    revealed_at_utc: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewHelpDrawerDto {
    attempt_id: String,
    items: Vec<ReviewHelpItemDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealedReviewHelpDto {
    event_id: String,
    attempt_id: String,
    level: u8,
    consequence: &'static str,
    title: String,
    content_markdown: String,
    source_digest: String,
    revealed_at_utc: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletedReviewAttemptDto {
    attempt: CanonicalReviewAttemptDto,
    judgement: &'static str,
    evidence_codes: Vec<String>,
    failure_reasons: Vec<ReviewFailureReasonDto>,
    completed_at_utc: String,
    completed_local_date: String,
    lifecycle: ProblemLifecycleStateDto,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFailureReasonDto {
    code: &'static str,
    other_text: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCompletionFactsDto {
    final_ac: bool,
    first_submission_result: String,
    final_result: String,
    total_submissions: u32,
    idea_independent: bool,
    implementation_independent: bool,
    debug_independence: &'static str,
    external_help: &'static str,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewHistoryItemDto {
    attempt: ReviewAttemptDto,
    status: &'static str,
    judgement: Option<&'static str>,
    completion_facts: Option<ReviewCompletionFactsDto>,
    evidence_codes: Vec<String>,
    failure_reasons: Vec<ReviewFailureReasonDto>,
    help_levels: Vec<u8>,
    completed_at_utc: Option<String>,
    completed_local_date: Option<String>,
    void_reason: Option<String>,
    voided_at_utc: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewHistoryDto {
    contest_id: u64,
    index: String,
    historical_best_review: Option<&'static str>,
    mastery: ProblemMasteryProjectionDto,
    attempts: Vec<ReviewHistoryItemDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalReviewHistoryDto {
    problem_id: String,
    historical_best_review: Option<&'static str>,
    mastery: ProblemMasteryProjectionDto,
    attempts: Vec<CanonicalReviewHistoryItemDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalReviewHistoryItemDto {
    attempt: CanonicalReviewAttemptDto,
    status: &'static str,
    judgement: Option<&'static str>,
    completion_facts: Option<ReviewCompletionFactsDto>,
    evidence_codes: Vec<String>,
    failure_reasons: Vec<ReviewFailureReasonDto>,
    help_levels: Vec<u8>,
    completed_at_utc: Option<String>,
    completed_local_date: Option<String>,
    void_reason: Option<String>,
    voided_at_utc: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemMasteryProjectionDto {
    current: ProblemMasteryEvidenceDto,
    historical_thoroughly_digested: bool,
    first_thoroughly_digested_local_date: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemMasteryEvidenceDto {
    recalls_problem: bool,
    multiple_solutions_clear: bool,
    knowledge_understood: bool,
    implementation_fluent: bool,
    can_adapt_or_create: bool,
    transfer_solved_independently: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProblemMasteryEvidenceInput {
    contest_id: u64,
    index: String,
    evidence: ProblemMasteryEvidenceDto,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalKnowledgeCandidateDispositionInput {
    problem_id: String,
    fingerprint: String,
    disposition: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanonicalKnowledgeCandidateAcceptInput {
    problem_id: String,
    fingerprint: String,
    knowledge_node_id: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalNoteBindingDto {
    vault_relative_path: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalNoteRelocationCandidateDto {
    vault_relative_path: String,
    occupied: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemMarkdownProjectionDto {
    content_digest: String,
    introduction_html: String,
    document_sections: Vec<SolutionRouteDto>,
    known_sections: Vec<KnownMarkdownSectionDto>,
    solution_routes: Vec<SolutionRouteDto>,
    warnings: Vec<MarkdownParseWarningDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum PersonalNoteReadStateDto {
    Ready {
        #[serde(rename = "vaultRelativePath")]
        vault_relative_path: String,
        relocated: bool,
        projection: ProblemMarkdownProjectionDto,
    },
    LocationAnomaly {
        #[serde(rename = "lastKnownPath")]
        last_known_path: String,
    },
    VaultUnavailable {
        #[serde(rename = "lastKnownPath")]
        last_known_path: String,
    },
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownMarkdownSectionDto {
    name: String,
    start_offset: usize,
    end_offset: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SolutionRouteDto {
    name: String,
    start_offset: usize,
    end_offset: usize,
    content_markdown: String,
    content_html: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownParseWarningDto {
    code: &'static str,
    name: String,
    count: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum StatementReadStateDto {
    Pending,
    Ready {
        #[serde(rename = "sanitizedHtml")]
        sanitized_html: String,
    },
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalStatementAssetDto {
    local_ref: String,
    media_type: String,
    bytes: Vec<u8>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestImportInput {
    contest_url: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualContestInput {
    contest_id: u64,
    title: String,
    source_url: String,
    starts_at_utc: Option<String>,
    problems: Vec<ManualProblemInput>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualProblemInput {
    index: String,
    title: String,
    source_url: String,
    statement_text: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestImportRunDto {
    contest_id: u64,
    import_status: &'static str,
    missing_snapshot_problems: Vec<String>,
    failed_snapshot_problems: Vec<String>,
}

#[tauri::command]
pub async fn import_codeforces_contest(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestImportInput,
) -> Result<ContestImportRunDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::import_codeforces_contest;

    let contest = acm_os_application::codeforces::locate_public_contest(&input.contest_url)
        .map_err(|_| "unsupported_contest_url")?;
    let contest_id = contest.contest_id();
    #[cfg(feature = "desktop-e2e")]
    let result = import_codeforces_contest(database.inner(), &DesktopE2eContestSource, contest)
        .await
        .map_err(contest_import_error_code)?;
    #[cfg(not(feature = "desktop-e2e"))]
    let result = {
        let source = acm_os_infrastructure::codeforces::CodeforcesHttpAdapter::new()
            .map_err(|_| "adapter_unavailable")?;
        import_codeforces_contest(database.inner(), &source, contest)
            .await
            .map_err(contest_import_error_code)?
    };
    Ok(ContestImportRunDto {
        contest_id,
        import_status: match result.persisted.status {
            acm_os_application::ContestImportStatus::Incomplete => "incomplete",
            acm_os_application::ContestImportStatus::Complete => "complete",
        },
        missing_snapshot_problems: result
            .persisted
            .missing_snapshot_problems
            .into_iter()
            .map(|problem| format!("{}{}", problem.contest().contest_id(), problem.index()))
            .collect(),
        failed_snapshot_problems: result
            .failed_snapshot_problems
            .into_iter()
            .map(|problem| format!("{}{}", problem.contest().contest_id(), problem.index()))
            .collect(),
    })
}

#[tauri::command]
pub async fn import_manual_codeforces_contest(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ManualContestInput,
) -> Result<ContestImportRunDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestImportPort;
    let problems = input
        .problems
        .into_iter()
        .map(|item| acm_os_application::ManualProblemDraft {
            index: item.index,
            title: item.title,
            source_url: item.source_url,
            statement_text: item.statement_text,
        })
        .collect::<Vec<_>>();
    let plan = acm_os_application::build_manual_codeforces_contest(
        input.contest_id,
        &input.title,
        &input.source_url,
        input.starts_at_utc,
        &problems,
    )
    .map_err(manual_contest_error_code)?;
    let mut persisted =
        database
            .persist_manifest(&plan.manifest)
            .await
            .map_err(|error| match error {
                acm_os_application::ContestImportPersistenceError::ManifestConflict => {
                    "manual_manifest_conflict"
                }
                _ => "manual_import_unavailable",
            })?;
    for snapshot in plan.snapshots_for_missing(&persisted.missing_snapshot_problems) {
        persisted = database
            .persist_first_snapshot(snapshot)
            .await
            .map_err(|_| "manual_import_unavailable")?;
    }
    Ok(ContestImportRunDto {
        contest_id: input.contest_id,
        import_status: match persisted.status {
            acm_os_application::ContestImportStatus::Complete => "complete",
            acm_os_application::ContestImportStatus::Incomplete => "incomplete",
        },
        missing_snapshot_problems: persisted
            .missing_snapshot_problems
            .iter()
            .map(|problem| format!("{}{}", problem.contest().contest_id(), problem.index()))
            .collect(),
        failed_snapshot_problems: Vec::new(),
    })
}

fn manual_contest_error_code(error: acm_os_application::ManualContestError) -> &'static str {
    match error {
        acm_os_application::ManualContestError::InvalidIdentity => "manual_invalid_identity",
        acm_os_application::ManualContestError::InvalidInput => "manual_invalid_input",
        acm_os_application::ManualContestError::DuplicateProblem => "manual_duplicate_problem",
    }
}

fn contest_import_error_code(error: acm_os_application::ContestImportSourceError) -> &'static str {
    match error {
        acm_os_application::ContestImportSourceError::Unavailable => "import_unavailable",
        acm_os_application::ContestImportSourceError::InvalidRemoteData => "invalid_remote_data",
    }
}

#[cfg(feature = "desktop-e2e")]
struct DesktopE2eContestSource;

#[cfg(feature = "desktop-e2e")]
impl acm_os_application::ContestImportSource for DesktopE2eContestSource {
    async fn fetch_manifest(
        &self,
        contest: &acm_os_domain::CodeforcesContestIdentity,
    ) -> Result<acm_os_application::ContestImportDraft, acm_os_application::ContestImportSourceError>
    {
        if contest.contest_id() != 1979 {
            return Err(acm_os_application::ContestImportSourceError::InvalidRemoteData);
        }
        let problem_a = acm_os_domain::CodeforcesProblemIdentity::new(contest.clone(), "A")
            .map_err(|_| acm_os_application::ContestImportSourceError::InvalidRemoteData)?;
        let problem_b = acm_os_domain::CodeforcesProblemIdentity::new(contest.clone(), "B")
            .map_err(|_| acm_os_application::ContestImportSourceError::InvalidRemoteData)?;
        let problem_c = acm_os_domain::CodeforcesProblemIdentity::new(contest.clone(), "C")
            .map_err(|_| acm_os_application::ContestImportSourceError::InvalidRemoteData)?;
        Ok(acm_os_application::ContestImportDraft {
            contest: contest.clone(),
            title: "Desktop E2E Contest".to_owned(),
            source_url: "https://codeforces.com/contest/1979".to_owned(),
            starts_at_utc: Some("2026-08-01T00:00:00Z".to_owned()),
            slots: vec![
                acm_os_application::ContestProblemSlotDraft {
                    ordinal: 1,
                    problem: problem_a,
                    title: "Desktop E2E Problem".to_owned(),
                    rating: Some(800),
                    source_url: "https://codeforces.com/contest/1979/problem/A".to_owned(),
                },
                acm_os_application::ContestProblemSlotDraft {
                    ordinal: 2,
                    problem: problem_b,
                    title: "Desktop E2E Study Problem".to_owned(),
                    rating: Some(900),
                    source_url: "https://codeforces.com/contest/1979/problem/B".to_owned(),
                },
                acm_os_application::ContestProblemSlotDraft {
                    ordinal: 3,
                    problem: problem_c,
                    title: "Desktop E2E Extra Study Problem".to_owned(),
                    rating: Some(1000),
                    source_url: "https://codeforces.com/contest/1979/problem/C".to_owned(),
                },
            ],
        })
    }

    async fn fetch_snapshot(
        &self,
        problem: &acm_os_domain::CodeforcesProblemIdentity,
    ) -> Result<
        acm_os_application::StatementSnapshotDraft,
        acm_os_application::ContestImportSourceError,
    > {
        if problem.contest().contest_id() != 1979 || !matches!(problem.index(), "A" | "B" | "C") {
            return Err(acm_os_application::ContestImportSourceError::InvalidRemoteData);
        }
        let html = "<div class=\"problem-statement\"><p>Desktop E2E statement.</p></div>";
        Ok(acm_os_application::StatementSnapshotDraft {
            problem: problem.clone(),
            source_html: html.to_owned(),
            sanitized_html: html.to_owned(),
            assets: Vec::new(),
        })
    }
}

#[tauri::command]
pub async fn contest_shelf(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<ContestShelfItemDto>, ()> {
    let manager = manager.inner().as_ref().map_err(|_| ())?;
    let database = manager.database(&vault_context).await.map_err(|_| ())?;
    use acm_os_application::ContestReadPort;
    database
        .list_contests()
        .await
        .map(|items| items.into_iter().map(contest_shelf_item_dto).collect())
        .map_err(|_| ())
}

#[tauri::command]
pub async fn contest_library_list_families(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<ContestLibraryFamilyDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::list_families(database.inner())
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|item| ContestLibraryFamilyDto {
                    family_id: item.family_id,
                    display_name: item.display_name,
                })
                .collect()
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_create_family(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryFamilyInput,
) -> Result<ContestLibraryFamilyDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_family(database.inner(), &input.display_name)
        .await
        .map(|item| ContestLibraryFamilyDto {
            family_id: item.family_id,
            display_name: item.display_name,
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_rename_family(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryFamilyRenameInput,
) -> Result<ContestLibraryFamilyDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::rename_family(database.inner(), input.family_id, &input.display_name)
        .await
        .map(|item| ContestLibraryFamilyDto {
            family_id: item.family_id,
            display_name: item.display_name,
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_delete_family(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryFamilyDeleteInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::delete_family(
        database.inner(),
        input.family_id,
        input.replacement_family_id,
    )
    .await
    .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_list_series(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryFamilyIdInput,
) -> Result<Vec<ContestLibrarySeriesDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::list_series(database.inner(), input.family_id)
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|item| ContestLibrarySeriesDto {
                    series_id: item.series_id,
                    family_id: item.family_id,
                    display_name: item.display_name,
                })
                .collect()
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_create_series(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibrarySeriesInput,
) -> Result<ContestLibrarySeriesDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_series(database.inner(), input.family_id, &input.display_name)
        .await
        .map(|item| ContestLibrarySeriesDto {
            series_id: item.series_id,
            family_id: item.family_id,
            display_name: item.display_name,
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_rename_series(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibrarySeriesRenameInput,
) -> Result<ContestLibrarySeriesDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::rename_series(database.inner(), input.series_id, &input.display_name)
        .await
        .map(|item| ContestLibrarySeriesDto {
            series_id: item.series_id,
            family_id: item.family_id,
            display_name: item.display_name,
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_delete_series(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibrarySeriesDeleteInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::delete_series(
        database.inner(),
        input.series_id,
        input.replacement_series_id,
    )
    .await
    .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_list_year_entities(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<ContestLibraryYearDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::list_year_entities(database.inner())
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|item| ContestLibraryYearDto {
                    year_id: item.year_id,
                    value: item.value,
                })
                .collect()
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_create_year(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryYearInput,
) -> Result<ContestLibraryYearDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_year(database.inner(), input.value)
        .await
        .map(|item| ContestLibraryYearDto {
            year_id: item.year_id,
            value: item.value,
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_rename_year(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryYearRenameInput,
) -> Result<ContestLibraryYearDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::rename_year(database.inner(), input.year_id, input.value)
        .await
        .map(|item| ContestLibraryYearDto {
            year_id: item.year_id,
            value: item.value,
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_delete_year(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryYearDeleteInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::delete_year(database.inner(), input.year_id, input.replacement_year_id)
        .await
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_list_years(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryYearsInput,
) -> Result<Vec<ContestLibraryYearDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let series = contest_library_series_filter(input.series)?;
    acm_os_application::list_years(database.inner(), input.family_id, series)
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|item| ContestLibraryYearDto {
                    year_id: item.year_id,
                    value: item.value,
                })
                .collect()
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_list_contest_placements(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestDetailInput,
) -> Result<Vec<ContestLibraryPlacementDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    acm_os_application::list_contest_placements(database.inner(), &contest)
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|item| ContestLibraryPlacementDto {
                    placement_id: item.placement_id,
                    family_id: item.family_id,
                    family_name: item.family_name,
                    series_id: item.series_id,
                    series_name: item.series_name,
                    year_id: item.year_id,
                    year: item.year,
                    ordinal: item.ordinal,
                })
                .collect()
        })
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_create_placement(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryPlacementInput,
) -> Result<ContestLibraryPlacementDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    acm_os_application::create_placement(
        database.inner(),
        acm_os_application::CreateContestPlacement {
            contest,
            family_id: input.family_id,
            series_id: input.series_id,
            year_id: input.year_id,
            year: None,
            ordinal: input.ordinal,
        },
    )
    .await
    .map(contest_library_placement_dto)
    .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_update_placement(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryPlacementUpdateInput,
) -> Result<ContestLibraryPlacementDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::update_placement(
        database.inner(),
        acm_os_application::UpdateContestPlacement {
            placement_id: input.placement_id,
            family_id: input.family_id,
            series_id: input.series_id,
            year_id: input.year_id,
            year: None,
            ordinal: input.ordinal,
        },
    )
    .await
    .map(contest_library_placement_dto)
    .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_remove_placement(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryPlacementRemoveInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::remove_placement(database.inner(), input.placement_id)
        .await
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_library_list_contests(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestLibraryListInput,
) -> Result<Vec<ContestShelfItemDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let scope = contest_library_scope(input.scope)?;
    let archive = contest_library_archive_filter(input.archive);
    acm_os_application::list_library_contests(database.inner(), scope, archive)
        .await
        .map(|items| items.into_iter().map(contest_shelf_item_dto).collect())
        .map_err(contest_library_error_code)
}

#[tauri::command]
pub async fn contest_detail(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestDetailInput,
) -> Result<ContestDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestReadPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    database
        .contest_detail(&contest)
        .await
        .map(contest_detail_dto)
        .map_err(contest_read_error_code)
}

#[tauri::command]
pub async fn edit_contest(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: EditContestInput,
) -> Result<ContestDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let new_contest = acm_os_domain::CodeforcesContestIdentity::new(input.new_contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let date = input.date.as_deref().map(acm_os_domain::LocalDate::parse_iso)
        .transpose().map_err(|_| "contest_date_invalid")?;
    let changes = acm_os_application::ContestEdit {
        contest: new_contest,
        title: input.title,
        source_url: validated_original_url(&input.source_url).map_err(|_| "contest_url_invalid")?.to_string(),
        date,
        archive_year: input.archive_year,
    };
    acm_os_application::edit_contest(database.inner(), &contest, changes)
        .await
        .map(contest_detail_dto)
        .map_err(acm_os_application::ContestEditError::code)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EditContestInput {
    contest_id: u64,
    new_contest_id: u64,
    title: String,
    source_url: String,
    date: Option<String>,
    archive_year: Option<u32>,
}

#[tauri::command]
pub async fn complete_contest_facts(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CompleteContestFactsInput,
) -> Result<ContestDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestFactsPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let facts = input
        .problems
        .into_iter()
        .map(|item| {
            Ok(acm_os_application::ContestProblemFactInput {
                problem: acm_os_domain::CodeforcesProblemIdentity::new(contest.clone(), item.index)
                    .map_err(|_| "invalid_problem_identity")?,
                final_contest_result: parse_contest_final_result_dto(&item.final_contest_result)?,
                upsolve_decision: parse_contest_upsolve_decision_dto(&item.upsolve_decision)?,
            })
        })
        .collect::<Result<Vec<_>, &'static str>>()?;
    database
        .complete_contest_facts(&contest, &facts)
        .await
        .map(contest_detail_dto)
        .map_err(contest_facts_error_code)
}

#[tauri::command]
pub async fn correct_contest_problem_facts(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CorrectContestProblemFactsInput,
) -> Result<ContestDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestCorrectionPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let correction = acm_os_application::ContestProblemCorrectionInput {
        problem: acm_os_domain::CodeforcesProblemIdentity::new(contest.clone(), input.index)
            .map_err(|_| "invalid_problem_identity")?,
        final_contest_result: parse_contest_final_result_dto(&input.final_contest_result)?,
        upsolve_decision: parse_contest_upsolve_decision_dto(&input.upsolve_decision)?,
    };
    database
        .correct_contest_problem_facts(&contest, &correction)
        .await
        .map(contest_detail_dto)
        .map_err(contest_correction_error_code)
}

#[tauri::command]
pub async fn set_contest_archived(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestArchiveInput,
) -> Result<ContestDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestManagementPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    database
        .set_contest_archived(&contest, input.archived)
        .await
        .map(contest_detail_dto)
        .map_err(contest_management_error_code)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestArchiveInput {
    contest_id: u64,
    archived: bool,
}

#[tauri::command]
pub async fn preview_delete_contest(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestDetailInput,
) -> Result<ContestDeletePreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestManagementPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    database
        .preview_delete_contest(&contest)
        .await
        .map(contest_delete_preview_dto)
        .map_err(contest_management_error_code)
}

#[tauri::command]
pub async fn delete_contest(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestDetailInput,
) -> Result<ContestDeletePreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestManagementPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    database
        .delete_contest(&contest)
        .await
        .map(contest_delete_preview_dto)
        .map_err(contest_management_error_code)
}

#[tauri::command]
pub async fn preview_contest_ai_analysis(
    input: ContestAiAnalysisInput,
) -> Result<ContestAiAnalysisPreviewDto, &'static str> {
    let _ = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    acm_os_application::preview_contest_ai_analysis(&input.raw_text)
        .map(contest_ai_analysis_preview_dto)
        .map_err(contest_ai_analysis_error_code)
}

#[tauri::command]
pub async fn save_contest_ai_analysis(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ContestAiAnalysisInput,
) -> Result<ContestDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestAiAnalysisPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let preview = database
        .preview_contest_ai_analysis(&input.raw_text)
        .await
        .map_err(contest_ai_analysis_error_code)?;
    database
        .save_contest_ai_analysis(&contest, &preview)
        .await
        .map(contest_detail_dto)
        .map_err(contest_ai_analysis_error_code)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SingleProblemInput {
    completion_date: Option<String>,
    mode: String,
    request_id: String,
    title: String,
    source_url: String,
    rating: Option<u32>,
    statement_text: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndependentProblemDto {
    imported_at_utc: String,
    statement_html: Option<String>,
    problem_id: String,
    title: String,
    source_url: String,
    rating: Option<u32>,
    has_statement_snapshot: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SingleProblemResultDto { problem_id: String }

fn codeforces_single_identity(url: &url::Url) -> Result<acm_os_domain::CodeforcesProblemIdentity, &'static str> {
    if !matches!(url.host_str(), Some("codeforces.com" | "www.codeforces.com")) || url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
        return Err("single_problem_invalid_codeforces_url");
    }
    let parts: Vec<_> = url.path().trim_end_matches('/').split('/').collect();
    let (contest, index) = match parts.as_slice() {
        ["", "problemset", "problem", contest, index] | ["", "contest", contest, "problem", index] => (*contest, *index),
        _ => return Err("single_problem_invalid_codeforces_url"),
    };
    let contest = acm_os_domain::CodeforcesContestIdentity::new(contest.parse().map_err(|_| "single_problem_invalid_codeforces_url")?)
        .map_err(|_| "single_problem_invalid_codeforces_url")?;
    acm_os_domain::CodeforcesProblemIdentity::new(contest, index).map_err(|_| "single_problem_invalid_codeforces_url")
}

#[tauri::command]
pub async fn import_single_problem(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: SingleProblemInput,
) -> Result<SingleProblemResultDto, &'static str> {
    use acm_os_application::{ContestImportSource, single_problem::{SingleProblemDraft, SingleProblemPort}};
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let completion_date = input.completion_date.as_deref().map(|date|
        acm_os_application::learning_calendar::parse_completion_date(date, command_local_date().map_err(|_| "local_calendar_unavailable")?)
            .map_err(completion_date_error)
    ).transpose()?;
    let source = input.source_url.trim();
    let url = if source.is_empty() { None } else {
        if source.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("single_problem_invalid_url"); }
        let mut url = url::Url::parse(source).map_err(|_| "single_problem_invalid_url")?;
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() { return Err("single_problem_invalid_url"); }
        url.set_fragment(None);
        Some(url)
    };
    let mut draft = match input.mode.as_str() {
        "codeforces" => {
            let identity = codeforces_single_identity(url.as_ref().ok_or("single_problem_invalid_codeforces_url")?)?;
            let adapter = acm_os_infrastructure::codeforces::CodeforcesHttpAdapter::new().map_err(|_| "single_problem_remote_unavailable")?;
            let manifest = adapter.fetch_manifest(identity.contest()).await.map_err(|_| "single_problem_remote_unavailable")?;
            let slot = manifest.slots.iter().find(|slot| slot.problem == identity).ok_or("single_problem_remote_not_found")?;
            let snapshot = adapter.fetch_snapshot(&identity).await.map_err(|_| "single_problem_remote_unavailable")?;
            SingleProblemDraft::from_codeforces(slot, snapshot).map_err(|e| e.code())?
        }
        "manual" => {
            let mut draft = SingleProblemDraft::manual(&input.title, url.as_ref().map(|u| u.as_str()).unwrap_or(""), &input.request_id, input.rating, &input.statement_text).map_err(|e| e.code())?;
            if let Some(url) = url.as_ref().filter(|url| matches!(url.host_str(), Some("codeforces.com" | "www.codeforces.com"))) {
                let identity = codeforces_single_identity(url)?;
                draft.platform = "codeforces".into(); draft.scope = identity.contest().contest_id().to_string(); draft.key = identity.index().into();
            }
            draft
        }
        _ => return Err("single_problem_invalid_input"),
    };
    draft.completion_date = completion_date;
    let id = database.inner().import_single_problem(&draft).await.map_err(|e| e.code())?;
    Ok(SingleProblemResultDto { problem_id: id.to_string() })
}

#[tauri::command]
pub async fn independent_problems(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<IndependentProblemDto>, &'static str> {
    use acm_os_application::single_problem::SingleProblemPort;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    database.inner().independent_problems().await.map_err(|e| e.code()).map(|items| items.into_iter().map(|item| IndependentProblemDto {
        imported_at_utc: item.imported_at_utc, statement_html: item.statement_html,
        problem_id: item.problem_id.to_string(), title: item.title, source_url: item.source_url,
        rating: item.rating, has_statement_snapshot: item.has_statement_snapshot,
    }).collect())
}

#[tauri::command]
pub async fn lightweight_problems(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<LightweightProblemItemDto>, ()> {
    let manager = manager.inner().as_ref().map_err(|_| ())?;
    let database = manager.database(&vault_context).await.map_err(|_| ())?;
    use acm_os_application::ContestReadPort;
    database
        .list_lightweight_problems()
        .await
        .map(|items| {
            items
                .into_iter()
                .map(lightweight_problem_item_dto)
                .collect()
        })
        .map_err(|_| ())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProblemLibraryInput {
    contest_id: u64,
    problem_ids: Vec<i64>,
    completion_date: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemLibraryPreviewDto {
    title: String,
    problems: Vec<ProblemLibraryPreviewItemDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemLibraryPreviewItemDto {
    problem_id: i64,
    index: String,
    title: String,
    already_added: bool,
}

#[tauri::command]
pub async fn preview_problem_library(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ProblemLibraryInput,
) -> Result<ProblemLibraryPreviewDto, &'static str> {
    use acm_os_application::ProblemLibraryPort;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let preview = database
        .preview_problem_library(&contest)
        .await
        .map_err(|_| "library_unavailable")?;
    Ok(ProblemLibraryPreviewDto {
        title: preview.title,
        problems: preview
            .problems
            .into_iter()
            .map(|item| ProblemLibraryPreviewItemDto {
                problem_id: item.problem_id,
                index: item.index,
                title: item.title,
                already_added: item.already_added,
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn add_problem_library_items(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ProblemLibraryInput,
) -> Result<(), &'static str> {
    use acm_os_application::ProblemLibraryPort;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_contest_identity")?;
    let completion_date = input.completion_date.as_deref().map(|date|
        acm_os_application::learning_calendar::parse_completion_date(date, command_local_date().map_err(|_| "local_calendar_unavailable")?)
            .map_err(completion_date_error)
    ).transpose()?;
    database
        .add_problem_library_items_on_date(&contest, &input.problem_ids, completion_date)
        .await
        .map_err(|error| match error {
            acm_os_application::ContestReadError::NotFound => "library_selection_invalid",
            _ => "library_unavailable",
        })
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProblemIdentityInput {
    problem_id: Option<String>,
    contest_id: Option<u64>,
    index: Option<String>,
}

impl ProblemIdentityInput {
    fn target(self) -> Result<acm_os_application::ProblemLibraryTarget, &'static str> {
        use acm_os_application::ProblemLibraryTarget;
        match (self.problem_id, self.contest_id, self.index) {
            (Some(id), None, None) => {
                let id = validate_internal_problem_id(&id)?;
                Ok(ProblemLibraryTarget::Canonical(id.parse().map_err(|_| "invalid_problem_id")?))
            }
            (None, Some(contest_id), Some(index)) => {
                let contest = acm_os_domain::CodeforcesContestIdentity::new(contest_id)
                    .map_err(|_| "invalid_problem_identity")?;
                Ok(ProblemLibraryTarget::Codeforces(acm_os_domain::CodeforcesProblemIdentity::new(contest, index)
                    .map_err(|_| "invalid_problem_identity")?))
            }
            _ => Err("invalid_problem_identity"),
        }
    }
}

#[tauri::command]
pub async fn delete_problem(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ProblemIdentityInput,
) -> Result<(), &'static str> {
    use acm_os_application::ProblemLibraryPort;
    let target = input.target()?;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    database.delete_problem(&target).await.map_err(|error| match error {
        acm_os_application::ContestReadError::NotFound => "problem_not_found",
        acm_os_application::ContestReadError::Unavailable => "problem_delete_unavailable",
    })
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateProblemInput {
    target: ProblemIdentityInput,
    title: String,
    source_url: String,
    rating: Option<u32>,
}

#[tauri::command]
pub async fn update_problem(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: UpdateProblemInput,
) -> Result<(), &'static str> {
    use acm_os_application::{ProblemLibraryPort, ProblemUpdate, ProblemUpdateError};
    let target = input.target.target()?;
    let changes = ProblemUpdate::validated(&input.title, &input.source_url, input.rating)
        .map_err(ProblemUpdateError::code)?;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    database.update_problem(&target, &changes).await.map_err(ProblemUpdateError::code)
}

#[tauri::command]
pub async fn lightweight_problem_detail(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<LightweightProblemDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestReadPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let problem = acm_os_domain::CodeforcesProblemIdentity::new(contest, input.index)
        .map_err(|_| "invalid_problem_identity")?;
    let today = command_local_date().ok();
    let detail = database
        .lightweight_problem_detail(&problem)
        .await
        .map_err(|error| match error {
            acm_os_application::ContestReadError::NotFound => "problem_not_found",
            acm_os_application::ContestReadError::Unavailable => "problem_unavailable",
        })?;
    use acm_os_application::ReviewAttemptPort;
    let review_in_progress = database
        .load_in_progress_review_attempt(&problem)
        .await
        .map_err(acm_os_application::ReviewAttemptError::code)?
        .is_some();
    Ok(lightweight_problem_detail_dto(
        detail,
        today,
        review_in_progress,
    ))
}

#[tauri::command]
pub async fn lightweight_problem_detail_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemDetailInput,
) -> Result<CanonicalProblemDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?;
    use acm_os_application::ContestReadPort;
    let today = command_local_date().ok();
    database
        .canonical_problem_detail(&problem_id)
        .await
        .map(|detail| canonical_problem_detail_dto(detail, today))
        .map_err(|error| match error {
            acm_os_application::ContestReadError::NotFound => "problem_not_found",
            acm_os_application::ContestReadError::Unavailable => "problem_unavailable",
        })
}

#[tauri::command]
pub async fn create_personal_note(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<PersonalNoteBindingDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let problem = acm_os_domain::CodeforcesProblemIdentity::new(contest, input.index)
        .map_err(|_| "invalid_problem_identity")?;
    acm_os_application::create_personal_note(database.inner(), &problem)
        .await
        .map(personal_note_binding_dto)
        .map_err(acm_os_application::PersonalNoteError::code)
}

#[tauri::command]
pub async fn create_personal_note_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<PersonalNoteBindingDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::create_personal_note_by_id(database.inner(), problem_id)
        .await
        .map(personal_note_binding_dto)
        .map_err(acm_os_application::PersonalNoteError::code)
}

#[tauri::command]
pub async fn transition_problem_lifecycle(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ProblemLifecycleCommandInput,
) -> Result<ProblemLifecycleStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    let action = parse_problem_lifecycle_action(&input.action)?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::transition_problem_lifecycle(database.inner(), &problem, action, today)
        .await
        .map(problem_lifecycle_state_dto)
        .map_err(acm_os_application::ProblemLifecycleError::code)
}

#[tauri::command]
pub async fn transition_problem_lifecycle_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemLifecycleCommandInput,
) -> Result<ProblemLifecycleStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let action = parse_problem_lifecycle_action(&input.action)?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::transition_problem_lifecycle_by_id(
        database.inner(),
        problem_id,
        action,
        today,
    )
    .await
    .map(problem_lifecycle_state_dto)
    .map_err(acm_os_application::ProblemLifecycleError::code)
}

fn codeforces_problem_identity(
    contest_id: u64,
    index: String,
) -> Result<acm_os_domain::ProblemIdentity, &'static str> {
    let legacy_contest = acm_os_domain::CodeforcesContestIdentity::new(contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let legacy_problem = acm_os_domain::CodeforcesProblemIdentity::new(legacy_contest, index)
        .map_err(|_| "invalid_problem_identity")?;
    let platform = acm_os_domain::PlatformKey::new(legacy_problem.contest().platform())
        .map_err(|_| "invalid_problem_identity")?;
    let contest_key =
        acm_os_domain::ExternalContestKey::new(legacy_problem.contest().contest_id().to_string())
            .map_err(|_| "invalid_problem_identity")?;
    acm_os_domain::ProblemIdentity::new(
        acm_os_domain::ContestIdentity::new(platform, contest_key),
        legacy_problem.index(),
    )
    .map_err(|_| "invalid_problem_identity")
}

fn validate_internal_problem_id(value: &str) -> Result<String, &'static str> {
    let parsed = value.parse::<i64>().map_err(|_| "invalid_problem_id")?;
    if parsed <= 0 {
        return Err("invalid_problem_id");
    }
    Ok(parsed.to_string())
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningCalendarInput {
    pub year: u32,
    pub month: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryCompletionDateDto {
    problem_id: String,
    problem_title: String,
    date: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveCompletionDateInput { problem_id: String, date: String }

fn completion_date_error(error: acm_os_application::learning_calendar::CompletionDateError) -> &'static str {
    use acm_os_application::learning_calendar::CompletionDateError;
    match error {
        CompletionDateError::InvalidDate => "invalid_completion_date",
        CompletionDateError::NotFound => "completion_problem_not_found",
        CompletionDateError::Unavailable => "completion_date_unavailable",
    }
}

#[tauri::command]
pub async fn library_completion_dates(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<Vec<LibraryCompletionDateDto>, &'static str> {
    use acm_os_application::learning_calendar::LearningCalendarPort;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    database.inner().library_completion_dates().await.map(|rows| rows.into_iter().map(|r| LibraryCompletionDateDto {
        problem_id: r.problem_id.to_string(), problem_title: r.problem_title, date: r.date,
    }).collect()).map_err(completion_date_error)
}

#[tauri::command]
pub async fn save_library_completion_date(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: SaveCompletionDateInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let id: i64 = input.problem_id.parse().map_err(|_| "invalid_problem_id")?;
    if id <= 0 { return Err("invalid_problem_id"); }
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::learning_calendar::save_completion_date(database.inner(), id, &input.date, today).await.map_err(completion_date_error)
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningCalendarEntryDto {
    pub date: String,
    pub problem_id: String,
    pub problem_title: String,
    pub kind: String,
    pub status: String,
    pub due_date: Option<String>,
    pub judgement: Option<String>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningCalendarDto {
    pub today: String,
    pub entries: Vec<LearningCalendarEntryDto>,
    pub participations: Vec<crate::participation_ipc::ParticipationDto>,
}

#[tauri::command]
pub async fn learning_calendar(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LearningCalendarInput,
) -> Result<LearningCalendarDto, &'static str> {
    use acm_os_application::learning_calendar::{calendar_month_range, LearningCalendarPort};
    use acm_os_application::contest_participation::ContestParticipationPort;
    let (start, end) =
        calendar_month_range(input.year, input.month).map_err(|_| "invalid_calendar_month")?;
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager
        .database(&vault_context)
        .await
        .map_err(|e| e.code())?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    let entries = database
        .inner()
        .load_learning_calendar(start, end, today)
        .await
        .map_err(today_error_code)?;
    Ok(LearningCalendarDto {
        participations: database.inner().calendar_contest_participations(start, end).await
            .map_err(crate::participation_ipc::error_code)?.into_iter().map(crate::participation_ipc::dto).collect(),
        today: today.to_iso_string(),
        entries: entries
            .into_iter()
            .map(|entry| LearningCalendarEntryDto {
                date: entry.date,
                problem_id: entry.problem_id.to_string(),
                problem_title: entry.problem_title,
                kind: entry.kind,
                status: entry.status,
                due_date: entry.due_date,
                judgement: entry.judgement,
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn today_snapshot(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: TodayLoadInput,
) -> Result<Option<TodaySnapshotDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    use acm_os_application::TodaySnapshotPort;
    let existing = database
        .inner()
        .load_today_snapshot(today)
        .await
        .map_err(today_error_code)?;
    let budget_minutes = if existing.is_some() {
        input.budget_minutes.unwrap_or(0)
    } else if let Some(minutes) = input.budget_minutes {
        minutes
    } else {
        use acm_os_application::WeeklyAcmBudgetPort;
        let schedule = database
            .inner()
            .load_weekly_acm_budget()
            .await
            .map_err(today_error_code)?;
        let Some(minutes) = acm_os_application::weekly_acm_budget_for_date(&schedule, today) else {
            return Ok(None);
        };
        minutes
    };
    acm_os_application::load_or_generate_today_snapshot(database.inner(), today, budget_minutes)
        .await
        .map(today_snapshot_dto)
        .map(Some)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn weekly_acm_budget(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<WeeklyAcmBudgetDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::load_weekly_acm_budget(database.inner())
        .await
        .map(weekly_acm_budget_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn save_weekly_acm_budget(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    schedule: WeeklyAcmBudgetDto,
) -> Result<WeeklyAcmBudgetDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let schedule = parse_weekly_acm_budget(schedule);
    acm_os_application::save_weekly_acm_budget(database.inner(), &schedule)
        .await
        .map(weekly_acm_budget_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn reorder_today(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: TodayReorderInput,
) -> Result<TodaySnapshotDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::reorder_today_snapshot(
        database.inner(),
        &input.plan_id,
        &input.ordered_entry_ids,
    )
    .await
    .map(today_snapshot_dto)
    .map_err(today_error_code)
}

#[tauri::command]
pub async fn complete_today_entry(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: TodayDoneInput,
) -> Result<TodaySnapshotDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::complete_today_entry(database.inner(), &input.plan_id, &input.entry_id)
        .await
        .map(today_snapshot_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn preview_today_replan(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: TodayReplanInput,
) -> Result<TodayReplanPreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::preview_today_replan(database.inner(), today, input.budget_minutes)
        .await
        .map(today_replan_preview_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn apply_today_replan(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    preview: TodayReplanPreviewDto,
) -> Result<TodaySnapshotDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let preview = parse_today_replan_preview(preview)?;
    acm_os_application::apply_today_replan(database.inner(), &preview)
        .await
        .map(today_snapshot_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn today_extra_suggestions(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<TodayExtraSuggestionsPreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::preview_today_extra_suggestions(database.inner(), today)
        .await
        .map(today_extra_suggestions_preview_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn accept_today_extra_suggestion(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: TodayAcceptSuggestionInput,
) -> Result<TodaySnapshotDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let preview = parse_today_extra_suggestions_preview(input.preview)?;
    acm_os_application::accept_today_extra_suggestion(database.inner(), &preview, &input.problem_id)
        .await
        .map(today_snapshot_dto)
        .map_err(today_error_code)
}

#[tauri::command]
pub async fn start_or_resume_review(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<ReviewAttemptDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let problem = acm_os_domain::CodeforcesProblemIdentity::new(contest, input.index)
        .map_err(|_| "invalid_problem_identity")?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::start_or_resume_review(database.inner(), &problem, today)
        .await
        .map(review_attempt_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn start_or_resume_review_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<CanonicalReviewAttemptDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::start_or_resume_review_by_id(database.inner(), problem_id, today)
        .await
        .map(canonical_review_attempt_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn review_focus(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ReviewFocusInput,
) -> Result<ReviewFocusDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if input.attempt_id.len() != 36 {
        return Err("invalid_review_attempt_identity");
    }
    acm_os_application::review_focus(database.inner(), &input.attempt_id)
        .await
        .map(review_focus_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn review_help_drawer(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ReviewFocusInput,
) -> Result<ReviewHelpDrawerDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if input.attempt_id.len() != 36 {
        return Err("invalid_review_attempt_identity");
    }
    acm_os_application::review_help_drawer(database.inner(), &input.attempt_id)
        .await
        .map(review_help_drawer_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn reveal_review_help(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: RevealReviewHelpInput,
) -> Result<RevealedReviewHelpDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if input.attempt_id.len() != 36 {
        return Err("invalid_review_attempt_identity");
    }
    let level = acm_os_domain::ReviewHelpLevel::from_number(input.level)
        .ok_or("invalid_review_help_level")?;
    acm_os_application::reveal_review_help(
        database.inner(),
        &input.attempt_id,
        level,
        input.impact_acknowledged,
    )
    .await
    .map(revealed_review_help_dto)
    .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn complete_review(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CompleteReviewInput,
) -> Result<CompletedReviewAttemptDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if input.attempt_id.len() != 36 {
        return Err("invalid_review_attempt_identity");
    }
    let completion = parse_review_completion_input(input)?;
    let completed_on = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    acm_os_application::complete_review(database.inner(), &completion.0, completion.1, completed_on)
        .await
        .map(completed_review_attempt_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn void_review(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: VoidReviewInput,
) -> Result<CanonicalReviewHistoryItemDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if input.attempt_id.len() != 36 {
        return Err("invalid_review_attempt_identity");
    }
    acm_os_application::void_review(database.inner(), &input.attempt_id, &input.reason)
        .await
        .map(canonical_review_history_item_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn review_attempt_history(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ReviewFocusInput,
) -> Result<CanonicalReviewHistoryItemDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if input.attempt_id.len() != 36 {
        return Err("invalid_review_attempt_identity");
    }
    acm_os_application::review_attempt_history_item(database.inner(), &input.attempt_id)
        .await
        .map(canonical_review_history_item_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn review_history(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<ReviewHistoryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let problem = acm_os_domain::CodeforcesProblemIdentity::new(contest, input.index)
        .map_err(|_| "invalid_problem_identity")?;
    acm_os_application::review_history(database.inner(), &problem)
        .await
        .map(review_history_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn review_history_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<CanonicalReviewHistoryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::review_history_by_id(database.inner(), problem_id)
        .await
        .map(canonical_review_history_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn update_problem_mastery_evidence(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: UpdateProblemMasteryEvidenceInput,
) -> Result<ProblemMasteryProjectionDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let problem = acm_os_domain::CodeforcesProblemIdentity::new(contest, input.index)
        .map_err(|_| "invalid_problem_identity")?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    let evidence = acm_os_domain::ProblemMasteryEvidence {
        recalls_problem: input.evidence.recalls_problem,
        multiple_solutions_clear: input.evidence.multiple_solutions_clear,
        knowledge_understood: input.evidence.knowledge_understood,
        implementation_fluent: input.evidence.implementation_fluent,
        can_adapt_or_create: input.evidence.can_adapt_or_create,
        transfer_solved_independently: input.evidence.transfer_solved_independently,
    };
    acm_os_application::update_problem_mastery_evidence(database.inner(), &problem, evidence, today)
        .await
        .map(problem_mastery_projection_dto)
        .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn update_problem_mastery_evidence_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalMasteryEvidenceInput,
) -> Result<ProblemMasteryProjectionDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let today = command_local_date().map_err(|_| "local_calendar_unavailable")?;
    let evidence = acm_os_domain::ProblemMasteryEvidence {
        recalls_problem: input.evidence.recalls_problem,
        multiple_solutions_clear: input.evidence.multiple_solutions_clear,
        knowledge_understood: input.evidence.knowledge_understood,
        implementation_fluent: input.evidence.implementation_fluent,
        can_adapt_or_create: input.evidence.can_adapt_or_create,
        transfer_solved_independently: input.evidence.transfer_solved_independently,
    };
    acm_os_application::update_problem_mastery_evidence_by_id(
        database.inner(),
        problem_id,
        evidence,
        today,
    )
    .await
    .map(problem_mastery_projection_dto)
    .map_err(acm_os_application::ReviewAttemptError::code)
}

#[tauri::command]
pub async fn delete_personal_note(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<ProblemLifecycleStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    acm_os_application::delete_personal_note(database.inner(), &problem)
        .await
        .map(problem_lifecycle_state_dto)
        .map_err(acm_os_application::PersonalNoteDeletionError::code)
}

#[tauri::command]
pub async fn delete_personal_note_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<ProblemLifecycleStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::delete_personal_note_by_id(database.inner(), problem_id)
        .await
        .map(problem_lifecycle_state_dto)
        .map_err(acm_os_application::PersonalNoteDeletionError::code)
}

#[tauri::command]
pub async fn personal_note_projection(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<PersonalNoteReadStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::PersonalNoteReadPort;
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    database
        .read_personal_note_projection(&problem)
        .await
        .map(personal_note_read_state_dto)
        .map_err(acm_os_application::PersonalNoteReadError::code)
}

#[tauri::command]
pub async fn personal_note_projection_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<PersonalNoteReadStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::read_personal_note_projection_by_id(database.inner(), problem_id)
        .await
        .map(personal_note_read_state_dto)
        .map_err(acm_os_application::PersonalNoteReadError::code)
}

#[tauri::command]
pub async fn personal_note_relocation_candidates(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<Vec<PersonalNoteRelocationCandidateDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    acm_os_application::personal_note_relocation_candidates(&*database, &problem)
        .await
        .map(|candidates| {
            candidates
                .into_iter()
                .map(|candidate| PersonalNoteRelocationCandidateDto {
                    vault_relative_path: candidate.vault_relative_path,
                    occupied: candidate.occupied,
                })
                .collect()
        })
        .map_err(acm_os_application::PersonalNoteBindingRepairError::code)
}

#[tauri::command]
pub async fn personal_note_relocation_candidates_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<Vec<PersonalNoteRelocationCandidateDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::personal_note_relocation_candidates_by_id(database.inner(), problem_id)
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|candidate| PersonalNoteRelocationCandidateDto {
                    vault_relative_path: candidate.vault_relative_path,
                    occupied: candidate.occupied,
                })
                .collect()
        })
        .map_err(acm_os_application::PersonalNoteBindingRepairError::code)
}

#[tauri::command]
pub async fn rebind_personal_note(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: RebindPersonalNoteInput,
) -> Result<PersonalNoteBindingDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    acm_os_application::rebind_personal_note(&*database, &problem, input.vault_relative_path)
        .await
        .map(personal_note_binding_dto)
        .map_err(acm_os_application::PersonalNoteBindingRepairError::code)
}

#[tauri::command]
pub async fn rebind_personal_note_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalRebindPersonalNoteInput,
) -> Result<PersonalNoteBindingDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::rebind_personal_note_by_id(
        database.inner(),
        problem_id,
        input.vault_relative_path,
    )
    .await
    .map(personal_note_binding_dto)
    .map_err(acm_os_application::PersonalNoteBindingRepairError::code)
}

#[tauri::command]
pub async fn confirm_personal_note_deleted(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<ProblemLifecycleStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    acm_os_application::confirm_personal_note_deleted(&*database, &problem)
        .await
        .map(problem_lifecycle_state_dto)
        .map_err(acm_os_application::PersonalNoteBindingRepairError::code)
}

#[tauri::command]
pub async fn confirm_personal_note_deleted_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<ProblemLifecycleStateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::confirm_personal_note_deleted_by_id(database.inner(), problem_id)
        .await
        .map(problem_lifecycle_state_dto)
        .map_err(acm_os_application::PersonalNoteBindingRepairError::code)
}

#[tauri::command]
pub async fn open_personal_note_in_obsidian(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    app: tauri::AppHandle,
    input: LightweightProblemDetailInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::{
        PersonalNoteReadPort, PersonalNoteReadState, WorkspaceConfigurationPort,
    };
    use tauri_plugin_opener::OpenerExt;

    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    let state = database
        .read_personal_note_projection(&problem)
        .await
        .map_err(acm_os_application::PersonalNoteReadError::code)?;
    let binding = match state {
        PersonalNoteReadState::Ready { binding, .. } => binding,
        PersonalNoteReadState::LocationAnomaly { .. } => return Err("note_location_anomaly"),
        PersonalNoteReadState::VaultUnavailable { .. } => return Err("vault_unavailable"),
    };
    let workspace = database
        .load_workspace_configuration()
        .await
        .map_err(|_| "workspace_unavailable")?
        .ok_or("workspace_unavailable")?;
    let uri = obsidian_open_uri(workspace.active_vault_path(), &binding.vault_relative_path)?;
    app.opener()
        .open_url(uri, None::<&str>)
        .map_err(|_| "obsidian_open_failed")
}

#[tauri::command]
pub async fn open_personal_note_in_obsidian_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    app: tauri::AppHandle,
    input: CanonicalProblemIdInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::{
        PersonalNoteReadPort, PersonalNoteReadState, WorkspaceConfigurationPort,
    };
    use tauri_plugin_opener::OpenerExt;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let state = database
        .read_personal_note_projection_by_id(problem_id)
        .await
        .map_err(acm_os_application::PersonalNoteReadError::code)?;
    let binding = match state {
        PersonalNoteReadState::Ready { binding, .. } => binding,
        PersonalNoteReadState::LocationAnomaly { .. } => return Err("note_location_anomaly"),
        PersonalNoteReadState::VaultUnavailable { .. } => return Err("vault_unavailable"),
    };
    let workspace = database
        .load_workspace_configuration()
        .await
        .map_err(|_| "workspace_unavailable")?
        .ok_or("workspace_unavailable")?;
    let uri = obsidian_open_uri(workspace.active_vault_path(), &binding.vault_relative_path)?;
    app.opener()
        .open_url(uri, None::<&str>)
        .map_err(|_| "obsidian_open_failed")
}

#[derive(Debug, serde::Deserialize)]
pub struct OpenOriginalOjInput {
    pub url: String,
}

#[tauri::command]
pub fn open_original_oj(
    app: tauri::AppHandle,
    input: OpenOriginalOjInput,
) -> Result<(), &'static str> {
    use tauri_plugin_opener::OpenerExt;

    let url = validated_original_url(&input.url)?;
    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(|_| "external_open_failed")
}

fn validated_original_url(raw: &str) -> Result<url::Url, &'static str> {
    let raw = raw.trim();
    if raw.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("unsafe_external_url");
    }
    let url = url::Url::parse(raw).map_err(|_| "unsafe_external_url")?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none()
        || !url.username().is_empty() || url.password().is_some()
    {
        return Err("unsafe_external_url");
    }
    Ok(url)
}

#[tauri::command]
pub async fn open_knowledge_in_obsidian(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    app: tauri::AppHandle,
    input: KnowledgeNodeInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::WorkspaceConfigurationPort;
    use tauri_plugin_opener::OpenerExt;

    let detail =
        acm_os_application::load_knowledge_detail(database.inner(), &input.knowledge_node_id)
            .await
            .map_err(knowledge_index_error_code)?;
    let workspace = database
        .load_workspace_configuration()
        .await
        .map_err(|_| "workspace_unavailable")?
        .ok_or("workspace_unavailable")?;
    let uri = obsidian_open_uri(
        workspace.active_vault_path(),
        &detail.node.vault_relative_path,
    )?;
    app.opener()
        .open_url(uri, None::<&str>)
        .map_err(|_| "obsidian_open_failed")
}

#[tauri::command]
pub async fn open_obsidian_graph(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    app: tauri::AppHandle,
) -> Result<ObsidianGraphOpenResult, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::WorkspaceConfigurationPort;
    use tauri_plugin_opener::OpenerExt;

    let workspace = database
        .load_workspace_configuration()
        .await
        .map_err(|_| "workspace_unavailable")?
        .ok_or("workspace_unavailable")?;
    let vault_name = obsidian_vault_name(workspace.active_vault_path())?;
    let first_attempt = run_obsidian_graph_command(&vault_name);
    match first_attempt {
        Ok(()) => return Ok(ObsidianGraphOpenResult::ConfirmedSuccess),
        Err(ObsidianGraphCommandError::SubmittedUnconfirmed) => {
            return Ok(ObsidianGraphOpenResult::SubmittedUnconfirmed)
        }
        Err(ObsidianGraphCommandError::CliDisabled) => return Err("obsidian_cli_disabled"),
        Err(_) => {}
    }

    // The CLI talks to an already-running Obsidian instance. Open the configured
    // vault through the registered protocol, then make a bounded number of attempts
    // while its command bridge becomes ready.
    let uri = obsidian_vault_uri(&vault_name)?;
    app.opener()
        .open_url(uri, None::<&str>)
        .map_err(|_| "obsidian_graph_open_failed")?;
    for _ in 0..OBSIDIAN_STARTUP_RETRY_COUNT {
        std::thread::sleep(OBSIDIAN_STARTUP_RETRY_INTERVAL);
        let result = run_obsidian_graph_command(&vault_name);
        match result {
            Ok(()) => return Ok(ObsidianGraphOpenResult::ConfirmedSuccess),
            Err(ObsidianGraphCommandError::SubmittedUnconfirmed) => {
                return Ok(ObsidianGraphOpenResult::SubmittedUnconfirmed)
            }
            Err(ObsidianGraphCommandError::CliDisabled) => return Err("obsidian_cli_disabled"),
            Err(_) => {}
        }
    }
    Err("obsidian_graph_open_failed")
}

#[tauri::command]
pub async fn knowledge_index(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeSearchInput,
) -> Result<KnowledgeIndexDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let projection = acm_os_application::rebuild_knowledge_index(database.inner())
        .await
        .map_err(knowledge_index_error_code)?;
    let nodes = if input.query.trim().is_empty() {
        projection.nodes
    } else {
        acm_os_application::search_knowledge_index(database.inner(), &input.query)
            .await
            .map_err(knowledge_index_error_code)?
    };
    Ok(KnowledgeIndexDto {
        nodes: nodes.into_iter().map(knowledge_node_dto).collect(),
        location_anomalies: projection
            .location_anomalies
            .into_iter()
            .map(knowledge_node_dto)
            .collect(),
        identity_conflicts: projection
            .identity_conflicts
            .into_iter()
            .map(|item| KnowledgeIdentityConflictDto {
                historical_knowledge_node_id: item.historical_knowledge_node_id,
                display_name: item.display_name,
                candidate_vault_relative_path: item.candidate_vault_relative_path,
            })
            .collect(),
    })
}

#[tauri::command]
pub async fn knowledge_relocation_candidates(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeNodeInput,
) -> Result<Vec<KnowledgeRelocationCandidateDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::knowledge_relocation_candidates(&*database, &input.knowledge_node_id)
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|item| KnowledgeRelocationCandidateDto {
                    vault_relative_path: item.vault_relative_path,
                    occupied: item.occupied,
                })
                .collect()
        })
        .map_err(acm_os_application::KnowledgeBindingRepairError::code)
}

#[tauri::command]
pub async fn rebind_knowledge_node(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: RebindKnowledgeNodeInput,
) -> Result<KnowledgeNodeDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::rebind_knowledge_node(
        &*database,
        &input.knowledge_node_id,
        input.vault_relative_path,
    )
    .await
    .map(knowledge_node_dto)
    .map_err(acm_os_application::KnowledgeBindingRepairError::code)
}

#[tauri::command]
pub async fn confirm_knowledge_markdown_deleted(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeNodeInput,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::confirm_knowledge_markdown_deleted(&*database, &input.knowledge_node_id)
        .await
        .map_err(acm_os_application::KnowledgeBindingRepairError::code)
}

#[tauri::command]
pub async fn resolve_knowledge_identity_conflict(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: ResolveKnowledgeIdentityConflictInput,
) -> Result<KnowledgeNodeDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::resolve_knowledge_identity_conflict(
        &*database,
        &input.historical_knowledge_node_id,
        &input.candidate_vault_relative_path,
        input.restore_old_identity,
    )
    .await
    .map(knowledge_node_dto)
    .map_err(acm_os_application::KnowledgeBindingRepairError::code)
}

#[tauri::command]
pub async fn knowledge_detail(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeNodeInput,
) -> Result<KnowledgeDetailDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::load_knowledge_detail(database.inner(), &input.knowledge_node_id)
        .await
        .map(knowledge_detail_dto)
        .map_err(knowledge_index_error_code)
}

#[tauri::command]
pub async fn confirm_knowledge_understanding(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeUnderstandingInput,
) -> Result<KnowledgeUnderstandingDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let level = knowledge_understanding_level(&input.level)?;
    let date = command_local_date().map_err(|_| "local_date_unavailable")?;
    acm_os_application::confirm_knowledge_understanding(
        database.inner(),
        &input.knowledge_node_id,
        level,
        date,
    )
    .await
    .map(knowledge_understanding_dto)
    .map_err(knowledge_index_error_code)
}

#[tauri::command]
pub async fn knowledge_reevaluation_suggestion(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeNodeInput,
) -> Result<KnowledgeReevaluationSuggestionDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::load_knowledge_reevaluation_suggestion(
        database.inner(),
        &input.knowledge_node_id,
    )
    .await
    .map(|v| KnowledgeReevaluationSuggestionDto {
        knowledge_node_id: v.knowledge_node_id,
        should_suggest: v.should_suggest,
        qualifying_problem_count: v.qualifying_problem_count,
    })
    .map_err(knowledge_index_error_code)
}

#[tauri::command]
pub async fn knowledge_candidates(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<Vec<KnowledgeCandidateDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_index = input.index.clone();
    let generic_problem = codeforces_problem_identity(input.contest_id, input.index)?;
    let items = acm_os_application::list_knowledge_candidates(database.inner(), &generic_problem)
        .await
        .map_err(knowledge_candidate_error_code)?;
    let index = acm_os_application::rebuild_knowledge_index(database.inner())
        .await
        .map_err(knowledge_index_error_code)?;
    Ok(items
        .into_iter()
        .map(|item| {
            knowledge_candidate_read_dto(item, input.contest_id, &problem_index, &index.nodes)
        })
        .collect())
}

#[tauri::command]
pub async fn knowledge_candidates_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemIdInput,
) -> Result<Vec<CanonicalKnowledgeCandidateDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let items = acm_os_application::list_knowledge_candidates_by_id(database.inner(), problem_id)
        .await
        .map_err(knowledge_candidate_error_code)?;
    let index = acm_os_application::rebuild_knowledge_index(database.inner())
        .await
        .map_err(knowledge_index_error_code)?;
    Ok(items
        .into_iter()
        .map(|item| canonical_knowledge_candidate_dto(item, &index.nodes))
        .collect())
}

#[tauri::command]
pub async fn register_knowledge_candidate(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeCandidateRegisterInput,
) -> Result<KnowledgeCandidateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_index = input.index.clone();
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    acm_os_application::register_knowledge_candidate(
        database.inner(),
        &problem,
        &input.fingerprint,
        &input.target_ref,
    )
    .await
    .map(|item| knowledge_candidate_read_dto(item, input.contest_id, &problem_index, &[]))
    .map_err(knowledge_candidate_error_code)
}

#[tauri::command]
pub async fn register_knowledge_candidate_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalKnowledgeCandidateRegisterInput,
) -> Result<CanonicalKnowledgeCandidateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let item = acm_os_application::register_knowledge_candidate_by_id(
        database.inner(),
        problem_id,
        &input.fingerprint,
        &input.target_ref,
    )
    .await
    .map_err(knowledge_candidate_error_code)?;
    Ok(canonical_knowledge_candidate_dto(item, &[]))
}

#[tauri::command]
pub async fn set_knowledge_candidate_disposition(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeCandidateDispositionInput,
) -> Result<KnowledgeCandidateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_index = input.index.clone();
    let problem = codeforces_problem_identity(input.contest_id, input.index)?;
    let disposition = match input.disposition.as_str() {
        "pending" => acm_os_application::KnowledgeCandidateDisposition::Pending,
        "acceptedIntent" => acm_os_application::KnowledgeCandidateDisposition::AcceptedIntent,
        "ignored" => acm_os_application::KnowledgeCandidateDisposition::Ignored,
        _ => return Err("invalid_candidate_disposition"),
    };
    acm_os_application::set_knowledge_candidate_disposition(
        database.inner(),
        &problem,
        &input.fingerprint,
        disposition,
    )
    .await
    .map(|item| knowledge_candidate_read_dto(item, input.contest_id, &problem_index, &[]))
    .map_err(knowledge_candidate_error_code)
}

#[tauri::command]
pub async fn set_knowledge_candidate_disposition_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalKnowledgeCandidateDispositionInput,
) -> Result<CanonicalKnowledgeCandidateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    let disposition = match input.disposition.as_str() {
        "pending" => acm_os_application::KnowledgeCandidateDisposition::Pending,
        "acceptedIntent" => acm_os_application::KnowledgeCandidateDisposition::AcceptedIntent,
        "ignored" => acm_os_application::KnowledgeCandidateDisposition::Ignored,
        _ => return Err("invalid_candidate_disposition"),
    };
    let item = acm_os_application::set_knowledge_candidate_disposition_by_id(
        database.inner(),
        problem_id,
        &input.fingerprint,
        disposition,
    )
    .await
    .map_err(knowledge_candidate_error_code)?;
    let index = acm_os_application::rebuild_knowledge_index(database.inner())
        .await
        .map_err(knowledge_index_error_code)?;
    Ok(canonical_knowledge_candidate_dto(item, &index.nodes))
}

#[tauri::command]
pub async fn accept_existing_knowledge_candidate(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: KnowledgeCandidateAcceptInput,
) -> Result<AcceptedKnowledgeCandidateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem = knowledge_candidate_problem(input.contest_id, input.index)?;
    let problem = acm_os_domain::ProblemIdentity::new(
        acm_os_domain::ContestIdentity::new(
            acm_os_domain::PlatformKey::new(problem.contest().platform())
                .map_err(|_| "invalid_problem_identity")?,
            acm_os_domain::ExternalContestKey::new(problem.contest().contest_id().to_string())
                .map_err(|_| "invalid_problem_identity")?,
        ),
        problem.index(),
    )
    .map_err(|_| "invalid_problem_identity")?;
    acm_os_application::accept_existing_knowledge_candidate(
        database.inner(),
        &problem,
        &input.fingerprint,
        &input.knowledge_node_id,
    )
    .await
    .map(|value| AcceptedKnowledgeCandidateDto {
        knowledge_node_id: value.knowledge_node_id,
        target_ref: value.target_ref,
    })
    .map_err(knowledge_candidate_error_code)
}

#[tauri::command]
pub async fn accept_existing_knowledge_candidate_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalKnowledgeCandidateAcceptInput,
) -> Result<AcceptedKnowledgeCandidateDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?
        .parse::<i64>()
        .map_err(|_| "invalid_problem_id")?;
    acm_os_application::accept_existing_knowledge_candidate_by_id(
        database.inner(),
        problem_id,
        &input.fingerprint,
        &input.knowledge_node_id,
    )
    .await
    .map(|value| AcceptedKnowledgeCandidateDto {
        knowledge_node_id: value.knowledge_node_id,
        target_ref: value.target_ref,
    })
    .map_err(knowledge_candidate_error_code)
}

fn knowledge_candidate_problem(
    contest_id: u64,
    index: String,
) -> Result<acm_os_domain::CodeforcesProblemIdentity, &'static str> {
    let contest = acm_os_domain::CodeforcesContestIdentity::new(contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    acm_os_domain::CodeforcesProblemIdentity::new(contest, index)
        .map_err(|_| "invalid_problem_identity")
}

fn knowledge_candidate_read_dto(
    value: acm_os_application::KnowledgeCandidateReadProjection,
    contest_id: u64,
    problem_index: &str,
    nodes: &[acm_os_application::KnowledgeNodeProjection],
) -> KnowledgeCandidateDto {
    knowledge_candidate_dto(
        acm_os_application::KnowledgeCandidateProjection {
            problem: acm_os_domain::CodeforcesProblemIdentity::new(
                acm_os_domain::CodeforcesContestIdentity::new(contest_id)
                    .expect("validated contest"),
                problem_index.to_owned(),
            )
            .expect("validated problem"),
            fingerprint: value.fingerprint,
            target_ref: value.target_ref,
            disposition: value.disposition,
        },
        nodes,
    )
}

fn knowledge_candidate_dto(
    value: acm_os_application::KnowledgeCandidateProjection,
    nodes: &[acm_os_application::KnowledgeNodeProjection],
) -> KnowledgeCandidateDto {
    let matches = nodes
        .iter()
        .filter(|node| {
            if value.target_ref.contains('/') {
                node.vault_relative_path
                    .strip_suffix(".md")
                    .is_some_and(|path| path.eq_ignore_ascii_case(&value.target_ref))
            } else {
                node.display_name.eq_ignore_ascii_case(&value.target_ref)
            }
        })
        .collect::<Vec<_>>();
    KnowledgeCandidateDto {
        contest_id: value.problem.contest().contest_id(),
        problem_index: value.problem.index().to_owned(),
        fingerprint: value.fingerprint,
        target_ref: value.target_ref,
        disposition: match value.disposition {
            acm_os_application::KnowledgeCandidateDisposition::Pending => "pending",
            acm_os_application::KnowledgeCandidateDisposition::AcceptedIntent => "acceptedIntent",
            acm_os_application::KnowledgeCandidateDisposition::Ignored => "ignored",
        },
        knowledge_node_id: (matches.len() == 1).then(|| matches[0].knowledge_node_id.clone()),
    }
}

fn canonical_knowledge_candidate_dto(
    value: acm_os_application::CanonicalKnowledgeCandidateReadProjection,
    nodes: &[acm_os_application::KnowledgeNodeProjection],
) -> CanonicalKnowledgeCandidateDto {
    let matches = nodes
        .iter()
        .filter(|node| {
            if value.target_ref.contains('/') {
                node.vault_relative_path
                    .strip_suffix(".md")
                    .is_some_and(|path| path.eq_ignore_ascii_case(&value.target_ref))
            } else {
                node.display_name.eq_ignore_ascii_case(&value.target_ref)
            }
        })
        .collect::<Vec<_>>();
    CanonicalKnowledgeCandidateDto {
        problem_id: value.problem_id,
        fingerprint: value.fingerprint,
        target_ref: value.target_ref,
        disposition: match value.disposition {
            acm_os_application::KnowledgeCandidateDisposition::Pending => "pending",
            acm_os_application::KnowledgeCandidateDisposition::AcceptedIntent => "acceptedIntent",
            acm_os_application::KnowledgeCandidateDisposition::Ignored => "ignored",
        },
        knowledge_node_id: (matches.len() == 1).then(|| matches[0].knowledge_node_id.clone()),
    }
}

fn knowledge_candidate_error_code(
    error: acm_os_application::KnowledgeCandidateError,
) -> &'static str {
    match error {
        acm_os_application::KnowledgeCandidateError::ProblemNotFound => "problem_not_found",
        acm_os_application::KnowledgeCandidateError::NotPersonal => {
            "candidate_requires_personal_problem"
        }
        acm_os_application::KnowledgeCandidateError::CandidateNotFound => "candidate_not_found",
        acm_os_application::KnowledgeCandidateError::InvalidFingerprint => {
            "invalid_candidate_fingerprint"
        }
        acm_os_application::KnowledgeCandidateError::InvalidTarget => "invalid_candidate_target",
        acm_os_application::KnowledgeCandidateError::PersistenceUnavailable => {
            "persistence_unavailable"
        }
        acm_os_application::KnowledgeCandidateError::IntegrityViolation => "integrity_violation",
    }
}

fn knowledge_node_dto(node: acm_os_application::KnowledgeNodeProjection) -> KnowledgeNodeDto {
    KnowledgeNodeDto {
        knowledge_node_id: node.knowledge_node_id,
        display_name: node.display_name,
        vault_relative_path: node.vault_relative_path,
        content_digest: node.content_digest,
        location_state: match node.location_state {
            acm_os_application::KnowledgeLocationState::Ready => "ready",
            acm_os_application::KnowledgeLocationState::LocationAnomaly => "locationAnomaly",
        },
    }
}

fn knowledge_understanding_level(
    value: &str,
) -> Result<acm_os_domain::KnowledgeUnderstandingLevel, &'static str> {
    match value {
        "notLearned" => Ok(acm_os_domain::KnowledgeUnderstandingLevel::NotLearned),
        "vague" => Ok(acm_os_domain::KnowledgeUnderstandingLevel::Vague),
        "basic" => Ok(acm_os_domain::KnowledgeUnderstandingLevel::Basic),
        "proficient" => Ok(acm_os_domain::KnowledgeUnderstandingLevel::Proficient),
        "deep" => Ok(acm_os_domain::KnowledgeUnderstandingLevel::Deep),
        _ => Err("invalid_understanding_level"),
    }
}

fn knowledge_understanding_dto(
    value: acm_os_application::KnowledgeUnderstandingProjection,
) -> KnowledgeUnderstandingDto {
    KnowledgeUnderstandingDto {
        knowledge_node_id: value.knowledge_node_id,
        current: knowledge_understanding_level_dto(value.current),
        historical_highest: knowledge_understanding_level_dto(value.historical_highest),
        first_reached_highest_on: value.first_reached_highest_on.to_iso_string(),
    }
}

fn knowledge_understanding_level_dto(
    value: acm_os_domain::KnowledgeUnderstandingLevel,
) -> &'static str {
    match value {
        acm_os_domain::KnowledgeUnderstandingLevel::NotLearned => "notLearned",
        acm_os_domain::KnowledgeUnderstandingLevel::Vague => "vague",
        acm_os_domain::KnowledgeUnderstandingLevel::Basic => "basic",
        acm_os_domain::KnowledgeUnderstandingLevel::Proficient => "proficient",
        acm_os_domain::KnowledgeUnderstandingLevel::Deep => "deep",
    }
}

fn knowledge_detail_dto(
    detail: acm_os_application::KnowledgeDetailProjection,
) -> KnowledgeDetailDto {
    KnowledgeDetailDto {
        node: knowledge_node_dto(detail.node),
        understanding: detail.understanding.map(knowledge_understanding_dto),
        incoming: detail
            .incoming
            .into_iter()
            .map(knowledge_node_dto)
            .collect(),
        outgoing: detail
            .outgoing
            .into_iter()
            .map(knowledge_node_dto)
            .collect(),
        related_problems: detail
            .related_problems
            .into_iter()
            .map(|item| RelatedKnowledgeProblemDto {
                problem_id: item.problem_id,
                title: item.title,
            })
            .collect(),
    }
}

fn knowledge_index_error_code(error: acm_os_application::KnowledgeIndexError) -> &'static str {
    match error {
        acm_os_application::KnowledgeIndexError::WorkspaceUnavailable => "workspace_unavailable",
        acm_os_application::KnowledgeIndexError::KnowledgeRootUnavailable => {
            "knowledge_root_unavailable"
        }
        acm_os_application::KnowledgeIndexError::KnowledgeNodeNotFound => {
            "knowledge_node_not_found"
        }
        acm_os_application::KnowledgeIndexError::PersistenceUnavailable => {
            "persistence_unavailable"
        }
        acm_os_application::KnowledgeIndexError::IntegrityViolation => "integrity_violation",
    }
}

fn obsidian_open_uri(active_vault: &str, relative_path: &str) -> Result<String, &'static str> {
    let vault = std::fs::canonicalize(active_vault).map_err(|_| "vault_unavailable")?;
    let target =
        std::fs::canonicalize(vault.join(relative_path)).map_err(|_| "note_open_failed")?;
    if !target.starts_with(&vault) || !target.is_file() {
        return Err("note_open_failed");
    }
    let mut uri = url::Url::parse("obsidian://open").map_err(|_| "note_open_failed")?;
    uri.query_pairs_mut()
        .append_pair("path", &obsidian_external_path(&target)?);
    // Obsidian treats `+` as a literal filename character in `path`; use URI
    // percent encoding for spaces instead of form-url-encoded spaces.
    Ok(String::from(uri).replace('+', "%20"))
}

fn obsidian_vault_name(active_vault: &str) -> Result<String, &'static str> {
    let vault = std::fs::canonicalize(active_vault).map_err(|_| "vault_unavailable")?;
    let name = vault
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .ok_or("vault_unavailable")?;
    Ok(name.to_owned())
}

const OBSIDIAN_CLI_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);
const OBSIDIAN_STARTUP_RETRY_COUNT: usize = 8;
const OBSIDIAN_STARTUP_RETRY_INTERVAL: std::time::Duration = std::time::Duration::from_millis(500);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ObsidianGraphCommandError {
    Unavailable,
    SubmittedUnconfirmed,
    CliDisabled,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ObsidianGraphOpenResult {
    ConfirmedSuccess,
    SubmittedUnconfirmed,
}

fn run_obsidian_graph_command(vault_name: &str) -> Result<(), ObsidianGraphCommandError> {
    let args = obsidian_graph_args(vault_name);
    for candidate in obsidian_cli_candidates() {
        match command_output_with_timeout(&candidate, &args, OBSIDIAN_CLI_TIMEOUT) {
            Ok(output)
                if classify_obsidian_cli_failure(
                    &String::from_utf8_lossy(&output.stdout),
                    &String::from_utf8_lossy(&output.stderr),
                ) == Some(ObsidianGraphCommandError::CliDisabled) =>
            {
                return Err(ObsidianGraphCommandError::CliDisabled);
            }
            Ok(output)
                if obsidian_cli_response_is_success(
                    output.status.success(),
                    &String::from_utf8_lossy(&output.stdout),
                    &String::from_utf8_lossy(&output.stderr),
                ) =>
            {
                return Ok(());
            }
            Ok(_) => {
                continue;
            }
            Err(CommandOutputError::NotFound) => continue,
            Err(error) => {
                return Err(map_obsidian_command_error(error));
            }
        }
    }
    Err(ObsidianGraphCommandError::Unavailable)
}

fn map_obsidian_command_error(error: CommandOutputError) -> ObsidianGraphCommandError {
    match error {
        CommandOutputError::NotFound => ObsidianGraphCommandError::Unavailable,
        CommandOutputError::TimedOut => ObsidianGraphCommandError::SubmittedUnconfirmed,
        CommandOutputError::Failed => ObsidianGraphCommandError::Failed,
    }
}

fn obsidian_graph_args(vault_name: &str) -> [String; 3] {
    [
        format!("vault={vault_name}"),
        "command".to_owned(),
        "id=graph:open".to_owned(),
    ]
}

fn obsidian_vault_uri(vault_name: &str) -> Result<String, &'static str> {
    let mut uri = url::Url::parse("obsidian://open").map_err(|_| "obsidian_graph_open_failed")?;
    uri.query_pairs_mut().append_pair("vault", vault_name);
    Ok(String::from(uri).replace('+', "%20"))
}

fn obsidian_cli_candidates() -> Vec<std::path::PathBuf> {
    let path_directories = std::env::var_os("PATH")
        .map(|value| std::env::split_paths(&value).collect())
        .unwrap_or_default();
    #[cfg(windows)]
    {
        return obsidian_cli_candidates_from_sources(
            path_directories,
            running_obsidian_executable_paths(),
            obsidian_standard_installation_roots(),
        );
    }
    #[cfg(not(windows))]
    {
        obsidian_cli_candidates_from_sources(path_directories, Vec::new(), Vec::new())
    }
}

fn obsidian_cli_candidates_from_sources(
    path_directories: Vec<std::path::PathBuf>,
    running_executables: Vec<std::path::PathBuf>,
    installation_roots: Vec<std::path::PathBuf>,
) -> Vec<std::path::PathBuf> {
    let mut candidates = Vec::new();
    for directory in path_directories {
        push_obsidian_com_candidate(&mut candidates, directory.join("Obsidian.com"));
    }
    for executable in running_executables {
        if executable
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("obsidian.exe"))
        {
            if let Some(parent) = executable.parent() {
                push_obsidian_com_candidate(&mut candidates, parent.join("Obsidian.com"));
            }
        }
    }
    for root in installation_roots {
        push_obsidian_com_candidate(&mut candidates, root.join("Obsidian/Obsidian.com"));
    }
    candidates
}

fn push_obsidian_com_candidate(
    candidates: &mut Vec<std::path::PathBuf>,
    candidate: std::path::PathBuf,
) {
    if !candidate.is_absolute()
        || !candidate.is_file()
        || !candidate
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("obsidian.com"))
        || candidates.iter().any(|existing| existing == &candidate)
    {
        return;
    }
    candidates.push(candidate);
}

#[cfg(windows)]
fn obsidian_standard_installation_roots() -> Vec<std::path::PathBuf> {
    ["LOCALAPPDATA", "PROGRAMFILES", "PROGRAMFILES(X86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(std::path::PathBuf::from)
        .collect()
}

#[cfg(windows)]
fn running_obsidian_executable_paths() -> Vec<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_VM_READ: u32 = 0x0010;
    const PROCESS_ID_CAPACITY: usize = 4096;

    #[link(name = "psapi")]
    unsafe extern "system" {
        fn EnumProcesses(process_ids: *mut u32, bytes: u32, bytes_returned: *mut u32) -> i32;
        fn GetModuleFileNameExW(
            process: *mut std::ffi::c_void,
            module: *mut std::ffi::c_void,
            filename: *mut u16,
            size: u32,
        ) -> u32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit_handle: i32, process_id: u32) -> *mut std::ffi::c_void;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }

    let mut process_ids = vec![0_u32; PROCESS_ID_CAPACITY];
    let mut bytes_returned = 0_u32;
    let enumerated = unsafe {
        EnumProcesses(
            process_ids.as_mut_ptr(),
            (process_ids.len() * std::mem::size_of::<u32>()) as u32,
            &mut bytes_returned,
        )
    };
    if enumerated == 0 {
        return Vec::new();
    }

    let count = (bytes_returned as usize / std::mem::size_of::<u32>()).min(process_ids.len());
    let mut paths = Vec::new();
    for process_id in process_ids.into_iter().take(count).filter(|id| *id != 0) {
        let process = unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
                0,
                process_id,
            )
        };
        if process.is_null() {
            continue;
        }
        let mut buffer = [0_u16; 1024];
        let length = unsafe {
            GetModuleFileNameExW(
                process,
                std::ptr::null_mut(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
            )
        };
        unsafe { CloseHandle(process) };
        if length == 0 {
            continue;
        }
        let path = std::ffi::OsString::from_wide(&buffer[..length as usize]);
        let path = std::path::PathBuf::from(path);
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("obsidian.exe"))
        {
            paths.push(path);
        }
    }
    paths
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CommandOutputError {
    NotFound,
    TimedOut,
    Failed,
}

fn command_output_with_timeout(
    program: &std::path::Path,
    args: &[String],
    timeout: std::time::Duration,
) -> Result<std::process::Output, CommandOutputError> {
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => CommandOutputError::NotFound,
            _ => CommandOutputError::Failed,
        })?;
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if child
            .try_wait()
            .map_err(|_| CommandOutputError::Failed)?
            .is_some()
        {
            return child
                .wait_with_output()
                .map_err(|_| CommandOutputError::Failed);
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CommandOutputError::TimedOut);
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

fn obsidian_cli_response_is_success(exit_success: bool, stdout: &str, stderr: &str) -> bool {
    exit_success && classify_obsidian_cli_failure(stdout, stderr).is_none()
}

fn classify_obsidian_cli_failure(stdout: &str, stderr: &str) -> Option<ObsidianGraphCommandError> {
    let output = format!("{stdout}\n{stderr}").trim().to_ascii_lowercase();
    if (output.contains("command line interface")
        && ["not enabled", "disabled", "enable"]
            .iter()
            .any(|marker| output.contains(marker)))
        || (output.contains("cli") && output.contains("not enabled"))
    {
        Some(ObsidianGraphCommandError::CliDisabled)
    } else {
        None
    }
}

fn obsidian_external_path(path: &std::path::Path) -> Result<String, &'static str> {
    let raw = path.to_str().ok_or("note_open_failed")?;
    Ok(normalize_windows_verbatim_path(raw))
}

fn normalize_windows_verbatim_path(path: &str) -> String {
    if let Some(unc_path) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc_path}");
    }
    path.strip_prefix(r"\\?\").unwrap_or(path).to_owned()
}

fn personal_note_read_state_dto(
    state: acm_os_application::PersonalNoteReadState,
) -> PersonalNoteReadStateDto {
    match state {
        acm_os_application::PersonalNoteReadState::Ready {
            binding,
            projection,
            relocated,
        } => PersonalNoteReadStateDto::Ready {
            vault_relative_path: binding.vault_relative_path,
            relocated,
            projection: problem_markdown_projection_dto(projection),
        },
        acm_os_application::PersonalNoteReadState::LocationAnomaly { binding } => {
            PersonalNoteReadStateDto::LocationAnomaly {
                last_known_path: binding.vault_relative_path,
            }
        }
        acm_os_application::PersonalNoteReadState::VaultUnavailable { binding } => {
            PersonalNoteReadStateDto::VaultUnavailable {
                last_known_path: binding.vault_relative_path,
            }
        }
    }
}

#[tauri::command]
pub async fn statement_assets(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: LightweightProblemDetailInput,
) -> Result<Vec<LocalStatementAssetDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    use acm_os_application::ContestReadPort;
    let contest = acm_os_domain::CodeforcesContestIdentity::new(input.contest_id)
        .map_err(|_| "invalid_problem_identity")?;
    let problem = acm_os_domain::CodeforcesProblemIdentity::new(contest, input.index)
        .map_err(|_| "invalid_problem_identity")?;
    database
        .statement_assets(&problem)
        .await
        .map(|assets| {
            assets
                .into_iter()
                .map(|asset| LocalStatementAssetDto {
                    local_ref: asset.local_ref,
                    media_type: asset.media_type,
                    bytes: asset.bytes,
                })
                .collect()
        })
        .map_err(contest_read_error_code)
}

#[tauri::command]
pub async fn statement_assets_by_id(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: CanonicalProblemDetailInput,
) -> Result<Vec<LocalStatementAssetDto>, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    let problem_id = validate_internal_problem_id(&input.problem_id)?;
    use acm_os_application::ContestReadPort;
    database
        .canonical_statement_assets(&problem_id)
        .await
        .map(|assets| {
            assets
                .into_iter()
                .map(|asset| LocalStatementAssetDto {
                    local_ref: asset.local_ref,
                    media_type: asset.media_type,
                    bytes: asset.bytes,
                })
                .collect()
        })
        .map_err(contest_read_error_code)
}

fn contest_shelf_item_dto(item: acm_os_application::ContestShelfItem) -> ContestShelfItemDto {
    ContestShelfItemDto {
        contest_id: item.contest.contest_id(),
        title: item.title,
        archive_year: item.archive_year,
        placements: item
            .placements
            .into_iter()
            .map(contest_library_placement_dto)
            .collect(),
        import_status: match item.import_status {
            acm_os_application::ContestImportStatus::Incomplete => "incomplete",
            acm_os_application::ContestImportStatus::Complete => "complete",
        },
        problem_count: item.problem_count,
        missing_snapshot_count: item.missing_snapshot_count,
        archived: item.archived,
    }
}

fn contest_detail_dto(item: acm_os_application::ContestDetail) -> ContestDetailDto {
    ContestDetailDto {
        contest_id: item.contest.contest_id(),
        title: item.title,
        source_url: item.source_url,
        contest_date: item.contest_date,
        archive_year: item.archive_year,
        import_status: match item.import_status {
            acm_os_application::ContestImportStatus::Incomplete => "incomplete",
            acm_os_application::ContestImportStatus::Complete => "complete",
        },
        facts_status: match item.facts_status {
            acm_os_application::ContestFactsStatus::Pending => "pending",
            acm_os_application::ContestFactsStatus::Completed => "completed",
        },
        problems: item
            .problems
            .into_iter()
            .map(contest_problem_detail_item_dto)
            .collect(),
        corrections: item
            .corrections
            .into_iter()
            .map(|event| ContestCorrectionEventDto {
                correction_id: event.correction_id,
                problem_index: event.problem_index,
                field: match event.field {
                    acm_os_application::ContestCorrectionField::FinalContestResult => {
                        "finalContestResult"
                    }
                    acm_os_application::ContestCorrectionField::UpsolveDecision => {
                        "upsolveDecision"
                    }
                },
                old_value: event.old_value,
                new_value: event.new_value,
                corrected_at_utc: event.corrected_at_utc,
            })
            .collect(),
        ai_analysis: item.ai_analysis.map(|analysis| ContestAiAnalysisDto {
            raw_text: analysis.raw_text,
            parse_status: contest_ai_parse_status_dto(analysis.parse_status),
            parsed_projection_json: analysis.parsed_projection_json,
            updated_at_utc: analysis.updated_at_utc,
        }),
        archived: item.archived,
    }
}

fn contest_delete_preview_dto(
    item: acm_os_application::ContestDeletePreview,
) -> ContestDeletePreviewDto {
    ContestDeletePreviewDto {
        contest_title: item.contest_title,
        relationship_count: item.relationship_count,
        cleanup_problem_count: item.cleanup_problem_count,
        preserved_problem_count: item.preserved_problem_count,
    }
}
fn contest_management_error_code(
    error: acm_os_application::ContestManagementError,
) -> &'static str {
    match error {
        acm_os_application::ContestManagementError::Unavailable => "contest_management_unavailable",
        acm_os_application::ContestManagementError::NotFound => "contest_not_found",
    }
}

fn contest_library_series_filter(
    value: ContestLibrarySeriesFilterDto,
) -> Result<acm_os_application::ContestLibrarySeriesFilter, &'static str> {
    Ok(match value {
        ContestLibrarySeriesFilterDto::Any => acm_os_application::ContestLibrarySeriesFilter::Any,
        ContestLibrarySeriesFilterDto::Exact { series_id } => {
            if series_id <= 0 {
                return Err("invalid_contest_library_id");
            }
            acm_os_application::ContestLibrarySeriesFilter::Exact(series_id)
        }
    })
}

fn contest_library_year_filter(
    value: ContestLibraryYearFilterDto,
) -> Result<acm_os_application::ContestLibraryYearFilter, &'static str> {
    Ok(match value {
        ContestLibraryYearFilterDto::Any => acm_os_application::ContestLibraryYearFilter::Any,
        ContestLibraryYearFilterDto::Exact { year_id } => {
            if year_id <= 0 {
                return Err("invalid_year");
            }
            acm_os_application::ContestLibraryYearFilter::Exact(year_id)
        }
    })
}

fn contest_library_scope(
    value: ContestLibraryScopeDto,
) -> Result<acm_os_application::ContestLibraryScope, &'static str> {
    match value {
        ContestLibraryScopeDto::All => Ok(acm_os_application::ContestLibraryScope::All),
        ContestLibraryScopeDto::Family {
            family_id,
            series,
            year,
        } => {
            if family_id <= 0 {
                return Err("invalid_contest_library_id");
            }
            Ok(acm_os_application::ContestLibraryScope::Family {
                family_id,
                series: contest_library_series_filter(series)?,
                year: contest_library_year_filter(year)?,
            })
        }
    }
}

fn contest_library_archive_filter(
    value: ContestLibraryArchiveFilterDto,
) -> acm_os_application::ContestLibraryArchiveFilter {
    match value {
        ContestLibraryArchiveFilterDto::All => acm_os_application::ContestLibraryArchiveFilter::All,
        ContestLibraryArchiveFilterDto::Active => {
            acm_os_application::ContestLibraryArchiveFilter::Active
        }
        ContestLibraryArchiveFilterDto::Archived => {
            acm_os_application::ContestLibraryArchiveFilter::Archived
        }
    }
}

fn contest_library_placement_dto(
    item: acm_os_application::ContestPlacement,
) -> ContestLibraryPlacementDto {
    ContestLibraryPlacementDto {
        placement_id: item.placement_id,
        family_id: item.family_id,
        family_name: item.family_name,
        series_id: item.series_id,
        series_name: item.series_name,
        year_id: item.year_id,
        year: item.year,
        ordinal: item.ordinal,
    }
}

fn contest_library_error_code(error: acm_os_application::ContestLibraryError) -> &'static str {
    match error {
        acm_os_application::ContestLibraryError::InvalidId => "invalid_contest_library_id",
        acm_os_application::ContestLibraryError::InvalidName => "invalid_name",
        acm_os_application::ContestLibraryError::InvalidYear => "invalid_year",
        acm_os_application::ContestLibraryError::InvalidOrdinal => "invalid_ordinal",
        acm_os_application::ContestLibraryError::FamilyNotFound => "family_not_found",
        acm_os_application::ContestLibraryError::SeriesNotFound => "series_not_found",
        acm_os_application::ContestLibraryError::ContestNotFound => "contest_not_found",
        acm_os_application::ContestLibraryError::PlacementNotFound => "placement_not_found",
        acm_os_application::ContestLibraryError::DuplicateFamilyName => "duplicate_family_name",
        acm_os_application::ContestLibraryError::DuplicateSeriesName => "duplicate_series_name",
        acm_os_application::ContestLibraryError::DuplicatePlacement => "duplicate_placement",
        acm_os_application::ContestLibraryError::SeriesFamilyMismatch => "series_family_mismatch",
        acm_os_application::ContestLibraryError::FamilyInUse => "family_in_use",
        acm_os_application::ContestLibraryError::SeriesInUse => "series_in_use",
        acm_os_application::ContestLibraryError::YearNotFound => "year_not_found",
        acm_os_application::ContestLibraryError::DuplicateYearValue => "duplicate_year_value",
        acm_os_application::ContestLibraryError::YearInUse => "year_in_use",
        acm_os_application::ContestLibraryError::PersistenceUnavailable => {
            "contest_library_persistence_unavailable"
        }
        acm_os_application::ContestLibraryError::IntegrityViolation => {
            "contest_library_integrity_violation"
        }
    }
}

fn contest_ai_analysis_preview_dto(
    item: acm_os_application::ContestAiAnalysisPreview,
) -> ContestAiAnalysisPreviewDto {
    ContestAiAnalysisPreviewDto {
        raw_text: item.raw_text,
        parse_status: contest_ai_parse_status_dto(item.parse_status),
        parsed_projection_json: item.parsed_projection_json,
    }
}

fn contest_ai_parse_status_dto(status: acm_os_application::ContestAiParseStatus) -> &'static str {
    match status {
        acm_os_application::ContestAiParseStatus::Complete => "complete",
        acm_os_application::ContestAiParseStatus::Partial => "partial",
        acm_os_application::ContestAiParseStatus::Failed => "failed",
    }
}

fn contest_ai_analysis_error_code(
    error: acm_os_application::ContestAiAnalysisError,
) -> &'static str {
    match error {
        acm_os_application::ContestAiAnalysisError::Unavailable => {
            "contest_ai_analysis_unavailable"
        }
        acm_os_application::ContestAiAnalysisError::NotFound => "contest_not_found",
        acm_os_application::ContestAiAnalysisError::Empty => "contest_ai_analysis_empty",
        acm_os_application::ContestAiAnalysisError::Invalid => "contest_ai_analysis_invalid",
    }
}

fn contest_problem_detail_item_dto(
    item: acm_os_application::ContestProblemDetailItem,
) -> ContestProblemDetailItemDto {
    ContestProblemDetailItemDto {
        contest_id: item.problem.problem.contest().contest_id(),
        index: item.problem.problem.index().to_owned(),
        title: item.problem.title,
        rating: item.problem.rating,
        has_statement_snapshot: item.problem.has_statement_snapshot,
        identity_type: problem_identity_type_dto(item.problem.identity_type),
        final_contest_result: item.final_contest_result.map(contest_final_result_dto),
        upsolve_decision: contest_upsolve_decision_dto(item.upsolve_decision),
        live_learning_status: learning_status_dto(item.live_learning_status),
    }
}

fn parse_contest_final_result_dto(
    value: &str,
) -> Result<acm_os_application::ContestFinalResult, &'static str> {
    match value {
        "unknown" => Ok(acm_os_application::ContestFinalResult::Unknown),
        "notAttempted" => Ok(acm_os_application::ContestFinalResult::NotAttempted),
        "accepted" => Ok(acm_os_application::ContestFinalResult::Accepted),
        "wrongAnswer" => Ok(acm_os_application::ContestFinalResult::WrongAnswer),
        "timeLimitExceeded" => Ok(acm_os_application::ContestFinalResult::TimeLimitExceeded),
        "memoryLimitExceeded" => Ok(acm_os_application::ContestFinalResult::MemoryLimitExceeded),
        "runtimeError" => Ok(acm_os_application::ContestFinalResult::RuntimeError),
        "compilationError" => Ok(acm_os_application::ContestFinalResult::CompilationError),
        "otherFailed" => Ok(acm_os_application::ContestFinalResult::OtherFailed),
        _ => Err("invalid_contest_result"),
    }
}
fn contest_final_result_dto(value: acm_os_application::ContestFinalResult) -> &'static str {
    match value {
        acm_os_application::ContestFinalResult::Unknown => "unknown",
        acm_os_application::ContestFinalResult::NotAttempted => "notAttempted",
        acm_os_application::ContestFinalResult::Accepted => "accepted",
        acm_os_application::ContestFinalResult::WrongAnswer => "wrongAnswer",
        acm_os_application::ContestFinalResult::TimeLimitExceeded => "timeLimitExceeded",
        acm_os_application::ContestFinalResult::MemoryLimitExceeded => "memoryLimitExceeded",
        acm_os_application::ContestFinalResult::RuntimeError => "runtimeError",
        acm_os_application::ContestFinalResult::CompilationError => "compilationError",
        acm_os_application::ContestFinalResult::OtherFailed => "otherFailed",
    }
}
fn parse_contest_upsolve_decision_dto(
    value: &str,
) -> Result<acm_os_application::ContestUpsolveDecision, &'static str> {
    match value {
        "planned" => Ok(acm_os_application::ContestUpsolveDecision::Planned),
        "notPlanned" => Ok(acm_os_application::ContestUpsolveDecision::NotPlanned),
        "undecided" => Ok(acm_os_application::ContestUpsolveDecision::Undecided),
        _ => Err("invalid_contest_upsolve_decision"),
    }
}
fn contest_upsolve_decision_dto(value: acm_os_application::ContestUpsolveDecision) -> &'static str {
    match value {
        acm_os_application::ContestUpsolveDecision::Planned => "planned",
        acm_os_application::ContestUpsolveDecision::NotPlanned => "notPlanned",
        acm_os_application::ContestUpsolveDecision::Undecided => "undecided",
    }
}
fn contest_facts_error_code(error: acm_os_application::ContestFactsError) -> &'static str {
    match error {
        acm_os_application::ContestFactsError::Unavailable => "contest_facts_unavailable",
        acm_os_application::ContestFactsError::NotFound => "contest_not_found",
        acm_os_application::ContestFactsError::ImportIncomplete => "contest_import_incomplete",
        acm_os_application::ContestFactsError::ContestDateMissing => "contest_date_missing",
        acm_os_application::ContestFactsError::ProblemSetMismatch => "contest_problem_set_mismatch",
        acm_os_application::ContestFactsError::AlreadyCompleted => {
            "contest_facts_already_completed"
        }
    }
}
fn contest_correction_error_code(
    error: acm_os_application::ContestCorrectionError,
) -> &'static str {
    match error {
        acm_os_application::ContestCorrectionError::Unavailable => "contest_correction_unavailable",
        acm_os_application::ContestCorrectionError::NotFound => "contest_problem_not_found",
        acm_os_application::ContestCorrectionError::FactsNotCompleted => {
            "contest_facts_not_completed"
        }
        acm_os_application::ContestCorrectionError::NoChange => "contest_correction_no_change",
    }
}

fn lightweight_problem_item_dto(
    item: acm_os_application::LightweightProblemItem,
) -> LightweightProblemItemDto {
    LightweightProblemItemDto {
        imported_at_utc: item.imported_at_utc,
        statement_html: item.statement_html,
        contest_id: item.problem.contest().contest_id(),
        index: item.problem.index().to_owned(),
        title: item.title,
        rating: item.rating,
        has_statement_snapshot: item.has_statement_snapshot,
        identity_type: problem_identity_type_dto(item.identity_type),
    }
}

fn lightweight_problem_detail_dto(
    item: acm_os_application::LightweightProblemDetail,
    today: Option<acm_os_domain::LocalDate>,
    review_in_progress: bool,
) -> LightweightProblemDetailDto {
    let review_action = if review_in_progress {
        Some("continueReview")
    } else {
        review_action_dto(&item.lifecycle, today)
    };
    LightweightProblemDetailDto {
        contest_id: item.problem.contest().contest_id(),
        index: item.problem.index().to_owned(),
        title: item.title,
        rating: item.rating,
        source_url: item.source_url,
        statement: match item.statement {
            acm_os_application::StatementReadState::Pending => StatementReadStateDto::Pending,
            acm_os_application::StatementReadState::Ready { sanitized_html } => {
                StatementReadStateDto::Ready { sanitized_html }
            }
        },
        identity_type: problem_identity_type_dto(item.identity_type),
        personal_note: item.personal_note.map(personal_note_binding_dto),
        lifecycle: problem_lifecycle_state_dto_with_review_state(
            item.lifecycle,
            review_in_progress,
        ),
        review_action,
    }
}

fn canonical_problem_detail_dto(
    item: acm_os_application::CanonicalProblemDetail,
    today: Option<acm_os_domain::LocalDate>,
) -> CanonicalProblemDetailDto {
    let review_action = if item.review_in_progress {
        Some("continueReview")
    } else {
        review_action_dto(&item.lifecycle, today)
    };
    CanonicalProblemDetailDto {
        problem_id: item.problem_id,
        title: item.title,
        rating: item.rating,
        source_url: item.source_url,
        statement: match item.statement {
            acm_os_application::StatementReadState::Pending => StatementReadStateDto::Pending,
            acm_os_application::StatementReadState::Ready { sanitized_html } => {
                StatementReadStateDto::Ready { sanitized_html }
            }
        },
        identity_type: problem_identity_type_dto(item.identity_type),
        personal_note: item.personal_note.map(personal_note_binding_dto),
        lifecycle: problem_lifecycle_state_dto_with_review_state(
            item.lifecycle,
            item.review_in_progress,
        ),
        review_action,
    }
}

fn review_action_dto(
    lifecycle: &acm_os_application::ProblemLifecycleState,
    today: Option<acm_os_domain::LocalDate>,
) -> Option<&'static str> {
    if lifecycle.identity_type != acm_os_application::ProblemIdentityType::Personal {
        return None;
    }
    let cycle = lifecycle.active_review_cycle.as_ref()?;
    let decision = acm_os_domain::ReviewEligibilityEngine::decide(
        lifecycle.learning_status,
        cycle.next_due_local_date,
        today?,
    )
    .ok()?;
    Some(if decision.started_early {
        "earlyCheck"
    } else {
        "startReview"
    })
}

fn problem_lifecycle_state_dto(
    state: acm_os_application::ProblemLifecycleState,
) -> ProblemLifecycleStateDto {
    problem_lifecycle_state_dto_with_review_state(state, false)
}

fn problem_lifecycle_state_dto_with_review_state(
    state: acm_os_application::ProblemLifecycleState,
    review_in_progress: bool,
) -> ProblemLifecycleStateDto {
    ProblemLifecycleStateDto {
        learning_status: learning_status_dto(state.learning_status),
        learning_status_since_utc: state.learning_status_since_utc,
        next_review_due_local_date: state
            .active_review_cycle
            .map(|cycle| cycle.next_due_local_date.to_iso_string()),
        available_actions: if state.identity_type
            == acm_os_application::ProblemIdentityType::Personal
            && !review_in_progress
        {
            acm_os_domain::ProblemLifecycleEngine::available_actions(state.learning_status)
                .iter()
                .copied()
                .map(problem_lifecycle_action_dto)
                .collect()
        } else {
            Vec::new()
        },
    }
}

fn learning_status_dto(status: acm_os_domain::LearningStatus) -> &'static str {
    match status {
        acm_os_domain::LearningStatus::Unstarted => "unstarted",
        acm_os_domain::LearningStatus::UpsolvePending => "upsolvePending",
        acm_os_domain::LearningStatus::Learning => "learning",
        acm_os_domain::LearningStatus::WaitingColdStart => "waitingColdStart",
        acm_os_domain::LearningStatus::Relearning => "relearning",
        acm_os_domain::LearningStatus::LongTermReview => "longTermReview",
    }
}

fn parse_problem_lifecycle_action(
    action: &str,
) -> Result<acm_os_domain::ProblemLifecycleAction, &'static str> {
    match action {
        "joinUpsolve" => Ok(acm_os_domain::ProblemLifecycleAction::JoinUpsolve),
        "startLearning" => Ok(acm_os_domain::ProblemLifecycleAction::StartLearning),
        "returnToPending" => Ok(acm_os_domain::ProblemLifecycleAction::ReturnToPending),
        "markUnderstood" => Ok(acm_os_domain::ProblemLifecycleAction::MarkUnderstood),
        "withdrawUnderstood" => Ok(acm_os_domain::ProblemLifecycleAction::WithdrawUnderstood),
        "startRelearning" => Ok(acm_os_domain::ProblemLifecycleAction::StartRelearning),
        "stopLearning" => Ok(acm_os_domain::ProblemLifecycleAction::StopLearning),
        _ => Err("invalid_lifecycle_action"),
    }
}

fn problem_lifecycle_action_dto(action: acm_os_domain::ProblemLifecycleAction) -> &'static str {
    match action {
        acm_os_domain::ProblemLifecycleAction::JoinUpsolve => "joinUpsolve",
        acm_os_domain::ProblemLifecycleAction::StartLearning => "startLearning",
        acm_os_domain::ProblemLifecycleAction::ReturnToPending => "returnToPending",
        acm_os_domain::ProblemLifecycleAction::MarkUnderstood => "markUnderstood",
        acm_os_domain::ProblemLifecycleAction::WithdrawUnderstood => "withdrawUnderstood",
        acm_os_domain::ProblemLifecycleAction::StartRelearning => "startRelearning",
        acm_os_domain::ProblemLifecycleAction::StopLearning => "stopLearning",
        acm_os_domain::ProblemLifecycleAction::DeletePersonalNote => "deletePersonalNote",
    }
}

fn review_attempt_dto(attempt: acm_os_application::ReviewAttempt) -> ReviewAttemptDto {
    ReviewAttemptDto {
        attempt_id: attempt.attempt_id,
        contest_id: attempt.problem.contest().contest_id(),
        index: attempt.problem.index().to_owned(),
        attempt_type: match attempt.attempt_type {
            acm_os_domain::ReviewAttemptType::FirstColdStart => "firstColdStart",
            acm_os_domain::ReviewAttemptType::LongTermReview => "longTermReview",
            acm_os_domain::ReviewAttemptType::EarlyCheck => "earlyCheck",
        },
        scheduled_due_local_date: attempt.scheduled_due_local_date.to_iso_string(),
        started_early: attempt.started_early,
        judgement_rule_version: attempt.judgement_rule_version,
        started_at_utc: attempt.started_at_utc,
    }
}

fn canonical_review_attempt_dto(
    attempt: acm_os_application::CanonicalReviewAttempt,
) -> CanonicalReviewAttemptDto {
    CanonicalReviewAttemptDto {
        attempt_id: attempt.attempt_id,
        problem_id: attempt.problem_id,
        attempt_type: match attempt.attempt_type {
            acm_os_domain::ReviewAttemptType::FirstColdStart => "firstColdStart",
            acm_os_domain::ReviewAttemptType::LongTermReview => "longTermReview",
            acm_os_domain::ReviewAttemptType::EarlyCheck => "earlyCheck",
        },
        scheduled_due_local_date: attempt.scheduled_due_local_date.to_iso_string(),
        started_early: attempt.started_early,
        judgement_rule_version: attempt.judgement_rule_version,
        started_at_utc: attempt.started_at_utc,
    }
}

fn review_focus_dto(view: acm_os_application::ReviewFocusView) -> ReviewFocusDto {
    ReviewFocusDto {
        attempt: canonical_review_attempt_dto(view.attempt),
        title: view.title,
        source_url: view.source_url,
        statement_sanitized_html: view.statement_sanitized_html,
        statement_assets: view
            .statement_assets
            .into_iter()
            .map(|asset| LocalStatementAssetDto {
                local_ref: asset.local_ref,
                media_type: asset.media_type,
                bytes: asset.bytes,
            })
            .collect(),
    }
}

fn review_help_drawer_dto(view: acm_os_application::ReviewHelpDrawerView) -> ReviewHelpDrawerDto {
    ReviewHelpDrawerDto {
        attempt_id: view.attempt_id,
        items: view
            .items
            .into_iter()
            .map(|item| ReviewHelpItemDto {
                level: item.level.number(),
                consequence: item.level.consequence_code(),
                available: item.available,
                revealed_at_utc: item.revealed_at_utc,
            })
            .collect(),
    }
}

fn revealed_review_help_dto(
    revealed: acm_os_application::RevealedReviewHelp,
) -> RevealedReviewHelpDto {
    RevealedReviewHelpDto {
        event_id: revealed.event_id,
        attempt_id: revealed.attempt_id,
        level: revealed.level.number(),
        consequence: revealed.level.consequence_code(),
        title: revealed.title,
        content_markdown: revealed.content_markdown,
        source_digest: revealed.source_digest,
        revealed_at_utc: revealed.revealed_at_utc,
    }
}

fn parse_review_completion_input(
    input: CompleteReviewInput,
) -> Result<(String, acm_os_application::ReviewCompletionInput), &'static str> {
    let attempt_id = input.attempt_id;
    let first_submission =
        parse_submission_fact(&input.first_submission_result, input.first_submission_other)?;
    let final_submission = parse_submission_fact(&input.final_result, input.final_result_other)?;
    let debug_independence = match input.debug_independence.as_str() {
        "notNeeded" => acm_os_domain::DebugIndependence::NotNeeded,
        "independent" => acm_os_domain::DebugIndependence::Independent,
        "usedSolvingHelp" => acm_os_domain::DebugIndependence::UsedSolvingHelp,
        _ => return Err("review_completion_facts_invalid"),
    };
    let external_help = match input.external_help.as_str() {
        "none" => acm_os_domain::ExternalHelpLevel::None,
        "solvingHint" => acm_os_domain::ExternalHelpLevel::SolvingHint,
        "fullSolution" => acm_os_domain::ExternalHelpLevel::FullSolution,
        _ => return Err("review_completion_facts_invalid"),
    };
    let failure_reasons = input
        .failure_reasons
        .into_iter()
        .map(parse_failure_reason_input)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((
        attempt_id,
        acm_os_application::ReviewCompletionInput {
            final_ac: input.final_ac,
            first_submission,
            final_submission,
            total_submissions: input.total_submissions,
            idea_independent: input.idea_independent,
            implementation_independent: input.implementation_independent,
            debug_independence,
            external_help,
            failure_reasons,
        },
    ))
}

fn parse_submission_fact(
    result: &str,
    other_text: Option<String>,
) -> Result<acm_os_application::SubmissionFact, &'static str> {
    let result = match result {
        "accepted" => acm_os_domain::SubmissionResult::Accepted,
        "wrongAnswer" => acm_os_domain::SubmissionResult::WrongAnswer,
        "timeLimitExceeded" => acm_os_domain::SubmissionResult::TimeLimitExceeded,
        "memoryLimitExceeded" => acm_os_domain::SubmissionResult::MemoryLimitExceeded,
        "runtimeError" => acm_os_domain::SubmissionResult::RuntimeError,
        "compilationError" => acm_os_domain::SubmissionResult::CompilationError,
        "other" => acm_os_domain::SubmissionResult::Other,
        _ => return Err("review_completion_facts_invalid"),
    };
    Ok(acm_os_application::SubmissionFact { result, other_text })
}

fn parse_failure_reason_input(
    input: ReviewFailureReasonInput,
) -> Result<acm_os_application::ReviewFailureReason, &'static str> {
    match (input.code.as_str(), input.other_text) {
        ("noIdea", None) => Ok(acm_os_application::ReviewFailureReason::NoIdea),
        ("keyPropertyBlocked", None) => {
            Ok(acm_os_application::ReviewFailureReason::KeyPropertyBlocked)
        }
        ("derivationBlocked", None) => {
            Ok(acm_os_application::ReviewFailureReason::DerivationBlocked)
        }
        ("cannotImplement", None) => Ok(acm_os_application::ReviewFailureReason::CannotImplement),
        ("implementationError", None) => {
            Ok(acm_os_application::ReviewFailureReason::ImplementationError)
        }
        ("boundaryError", None) => Ok(acm_os_application::ReviewFailureReason::BoundaryError),
        ("complexityError", None) => Ok(acm_os_application::ReviewFailureReason::ComplexityError),
        ("other", Some(text)) => Ok(acm_os_application::ReviewFailureReason::Other(text)),
        _ => Err("invalid_review_failure_reason"),
    }
}

fn completed_review_attempt_dto(
    completed: acm_os_application::CompletedReviewAttempt,
) -> CompletedReviewAttemptDto {
    CompletedReviewAttemptDto {
        attempt: canonical_review_attempt_dto(completed.attempt),
        judgement: review_judgement_dto(completed.judgement),
        evidence_codes: completed.evidence_codes,
        failure_reasons: completed
            .failure_reasons
            .into_iter()
            .map(review_failure_reason_dto)
            .collect(),
        completed_at_utc: completed.completed_at_utc,
        completed_local_date: completed.completed_local_date.to_iso_string(),
        lifecycle: problem_lifecycle_state_dto(completed.lifecycle),
    }
}

fn review_history_dto(history: acm_os_application::ReviewHistoryView) -> ReviewHistoryDto {
    ReviewHistoryDto {
        contest_id: history.problem.contest().contest_id(),
        index: history.problem.index().to_owned(),
        historical_best_review: history.historical_best_review.map(review_judgement_dto),
        mastery: problem_mastery_projection_dto(history.mastery),
        attempts: history
            .attempts
            .into_iter()
            .map(review_history_item_dto)
            .collect(),
    }
}

fn canonical_review_history_dto(
    history: acm_os_application::CanonicalReviewHistoryView,
) -> CanonicalReviewHistoryDto {
    let problem_id = history.problem_id.clone();
    CanonicalReviewHistoryDto {
        problem_id,
        historical_best_review: history.historical_best_review.map(review_judgement_dto),
        mastery: problem_mastery_projection_dto(history.mastery),
        attempts: history
            .attempts
            .into_iter()
            .map(canonical_review_history_item_dto)
            .collect(),
    }
}

fn canonical_review_history_item_dto(
    item: acm_os_application::CanonicalReviewHistoryItem,
) -> CanonicalReviewHistoryItemDto {
    CanonicalReviewHistoryItemDto {
        attempt: CanonicalReviewAttemptDto {
            attempt_id: item.attempt_id,
            problem_id: item.problem_id,
            attempt_type: match item.attempt_type {
                acm_os_domain::ReviewAttemptType::FirstColdStart => "firstColdStart",
                acm_os_domain::ReviewAttemptType::LongTermReview => "longTermReview",
                acm_os_domain::ReviewAttemptType::EarlyCheck => "earlyCheck",
            },
            scheduled_due_local_date: item.scheduled_due_local_date.to_iso_string(),
            started_early: item.started_early,
            judgement_rule_version: item.judgement_rule_version,
            started_at_utc: item.started_at_utc,
        },
        status: match item.status {
            acm_os_application::ReviewAttemptStatus::InProgress => "inProgress",
            acm_os_application::ReviewAttemptStatus::Completed => "completed",
            acm_os_application::ReviewAttemptStatus::Void => "void",
        },
        judgement: item.judgement.map(review_judgement_dto),
        completion_facts: item
            .completion_input
            .as_ref()
            .map(|input| ReviewCompletionFactsDto {
                final_ac: input.final_ac,
                first_submission_result: submission_fact_dto(&input.first_submission),
                final_result: submission_fact_dto(&input.final_submission),
                total_submissions: input.total_submissions,
                idea_independent: input.idea_independent,
                implementation_independent: input.implementation_independent,
                debug_independence: match input.debug_independence {
                    acm_os_domain::DebugIndependence::NotNeeded => "notNeeded",
                    acm_os_domain::DebugIndependence::Independent => "independent",
                    acm_os_domain::DebugIndependence::UsedSolvingHelp => "usedSolvingHelp",
                },
                external_help: match input.external_help {
                    acm_os_domain::ExternalHelpLevel::None => "none",
                    acm_os_domain::ExternalHelpLevel::SolvingHint => "solvingHint",
                    acm_os_domain::ExternalHelpLevel::FullSolution => "fullSolution",
                },
            }),
        evidence_codes: item.evidence_codes,
        failure_reasons: item
            .failure_reasons
            .into_iter()
            .map(review_failure_reason_dto)
            .collect(),
        help_levels: item
            .help_levels
            .into_iter()
            .map(|level| level.number())
            .collect(),
        completed_at_utc: item.completed_at_utc,
        completed_local_date: item.completed_local_date.map(|date| date.to_iso_string()),
        void_reason: item.void_reason,
        voided_at_utc: item.voided_at_utc,
    }
}

fn problem_mastery_projection_dto(
    projection: acm_os_application::ProblemMasteryProjection,
) -> ProblemMasteryProjectionDto {
    ProblemMasteryProjectionDto {
        current: ProblemMasteryEvidenceDto {
            recalls_problem: projection.current.recalls_problem,
            multiple_solutions_clear: projection.current.multiple_solutions_clear,
            knowledge_understood: projection.current.knowledge_understood,
            implementation_fluent: projection.current.implementation_fluent,
            can_adapt_or_create: projection.current.can_adapt_or_create,
            transfer_solved_independently: projection.current.transfer_solved_independently,
        },
        historical_thoroughly_digested: projection.historical_thoroughly_digested,
        first_thoroughly_digested_local_date: projection
            .first_thoroughly_digested_local_date
            .map(|date| date.to_iso_string()),
    }
}

fn review_history_item_dto(item: acm_os_application::ReviewHistoryItem) -> ReviewHistoryItemDto {
    ReviewHistoryItemDto {
        attempt: review_attempt_dto(item.attempt),
        status: match item.status {
            acm_os_application::ReviewAttemptStatus::InProgress => "inProgress",
            acm_os_application::ReviewAttemptStatus::Completed => "completed",
            acm_os_application::ReviewAttemptStatus::Void => "void",
        },
        judgement: item.judgement.map(review_judgement_dto),
        completion_facts: item
            .completion_input
            .as_ref()
            .map(|input| ReviewCompletionFactsDto {
                final_ac: input.final_ac,
                first_submission_result: submission_fact_dto(&input.first_submission),
                final_result: submission_fact_dto(&input.final_submission),
                total_submissions: input.total_submissions,
                idea_independent: input.idea_independent,
                implementation_independent: input.implementation_independent,
                debug_independence: match input.debug_independence {
                    acm_os_domain::DebugIndependence::NotNeeded => "notNeeded",
                    acm_os_domain::DebugIndependence::Independent => "independent",
                    acm_os_domain::DebugIndependence::UsedSolvingHelp => "usedSolvingHelp",
                },
                external_help: match input.external_help {
                    acm_os_domain::ExternalHelpLevel::None => "none",
                    acm_os_domain::ExternalHelpLevel::SolvingHint => "solvingHint",
                    acm_os_domain::ExternalHelpLevel::FullSolution => "fullSolution",
                },
            }),
        evidence_codes: item.evidence_codes,
        failure_reasons: item
            .failure_reasons
            .into_iter()
            .map(review_failure_reason_dto)
            .collect(),
        help_levels: item
            .help_levels
            .into_iter()
            .map(|level| level.number())
            .collect(),
        completed_at_utc: item.completed_at_utc,
        completed_local_date: item.completed_local_date.map(|date| date.to_iso_string()),
        void_reason: item.void_reason,
        voided_at_utc: item.voided_at_utc,
    }
}

fn submission_fact_dto(fact: &acm_os_application::SubmissionFact) -> String {
    match fact.result {
        acm_os_domain::SubmissionResult::Accepted => "accepted".to_owned(),
        acm_os_domain::SubmissionResult::WrongAnswer => "wrongAnswer".to_owned(),
        acm_os_domain::SubmissionResult::TimeLimitExceeded => "timeLimitExceeded".to_owned(),
        acm_os_domain::SubmissionResult::MemoryLimitExceeded => "memoryLimitExceeded".to_owned(),
        acm_os_domain::SubmissionResult::RuntimeError => "runtimeError".to_owned(),
        acm_os_domain::SubmissionResult::CompilationError => "compilationError".to_owned(),
        acm_os_domain::SubmissionResult::Other => {
            format!("other:{}", fact.other_text.as_deref().unwrap_or_default())
        }
    }
}

fn review_failure_reason_dto(
    reason: acm_os_application::ReviewFailureReason,
) -> ReviewFailureReasonDto {
    match reason {
        acm_os_application::ReviewFailureReason::NoIdea => ReviewFailureReasonDto {
            code: "noIdea",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::KeyPropertyBlocked => ReviewFailureReasonDto {
            code: "keyPropertyBlocked",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::DerivationBlocked => ReviewFailureReasonDto {
            code: "derivationBlocked",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::CannotImplement => ReviewFailureReasonDto {
            code: "cannotImplement",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::ImplementationError => ReviewFailureReasonDto {
            code: "implementationError",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::BoundaryError => ReviewFailureReasonDto {
            code: "boundaryError",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::ComplexityError => ReviewFailureReasonDto {
            code: "complexityError",
            other_text: None,
        },
        acm_os_application::ReviewFailureReason::Other(text) => ReviewFailureReasonDto {
            code: "other",
            other_text: Some(text),
        },
    }
}

fn review_judgement_dto(judgement: acm_os_domain::ReviewJudgement) -> &'static str {
    match judgement {
        acm_os_domain::ReviewJudgement::Mastered => "mastered",
        acm_os_domain::ReviewJudgement::Partial => "partial",
        acm_os_domain::ReviewJudgement::Fail => "fail",
    }
}

fn problem_identity_type_dto(
    identity_type: acm_os_application::ProblemIdentityType,
) -> &'static str {
    match identity_type {
        acm_os_application::ProblemIdentityType::Lightweight => "lightweight",
        acm_os_application::ProblemIdentityType::Personal => "personal",
    }
}

fn personal_note_binding_dto(
    binding: acm_os_application::PersonalNoteBinding,
) -> PersonalNoteBindingDto {
    PersonalNoteBindingDto {
        vault_relative_path: binding.vault_relative_path,
    }
}

fn problem_markdown_projection_dto(
    projection: acm_os_application::ProblemMarkdownProjection,
) -> ProblemMarkdownProjectionDto {
    ProblemMarkdownProjectionDto {
        content_digest: projection.content_digest,
        introduction_html: projection.introduction_html,
        document_sections: projection.document_sections.into_iter().map(|section| SolutionRouteDto {
            name: section.name, start_offset: section.start_offset, end_offset: section.end_offset,
            content_markdown: section.content_markdown, content_html: section.content_html,
        }).collect(),
        known_sections: projection
            .known_sections
            .into_iter()
            .map(|section| KnownMarkdownSectionDto {
                name: section.name,
                start_offset: section.start_offset,
                end_offset: section.end_offset,
            })
            .collect(),
        solution_routes: projection
            .solution_routes
            .into_iter()
            .map(|route| SolutionRouteDto {
                name: route.name,
                start_offset: route.start_offset,
                end_offset: route.end_offset,
                content_markdown: route.content_markdown,
                content_html: route.content_html,
            })
            .collect(),
        warnings: projection
            .warnings
            .into_iter()
            .map(|warning| match warning {
                acm_os_application::MarkdownParseWarning::DuplicateKnownSection { name, count } => {
                    MarkdownParseWarningDto {
                        code: "duplicate_known_section",
                        name,
                        count,
                    }
                }
            })
            .collect(),
    }
}

fn contest_read_error_code(error: acm_os_application::ContestReadError) -> &'static str {
    match error {
        acm_os_application::ContestReadError::NotFound => "not_found",
        acm_os_application::ContestReadError::Unavailable => "unavailable",
    }
}

fn today_snapshot_dto(snapshot: acm_os_application::TodaySnapshot) -> TodaySnapshotDto {
    TodaySnapshotDto {
        plan_id: snapshot.plan_id,
        local_date: snapshot.local_date.to_iso_string(),
        budget_minutes: snapshot.budget_minutes,
        planned_minutes: snapshot.planned_minutes,
        over_budget_minutes: snapshot.over_budget_minutes,
        review_only_streak: snapshot.review_only_streak,
        entries: snapshot.entries.into_iter().map(today_entry_dto).collect(),
    }
}

fn weekly_acm_budget_dto(
    schedule: acm_os_application::WeeklyAcmBudgetSchedule,
) -> WeeklyAcmBudgetDto {
    WeeklyAcmBudgetDto {
        monday: schedule.monday,
        tuesday: schedule.tuesday,
        wednesday: schedule.wednesday,
        thursday: schedule.thursday,
        friday: schedule.friday,
        saturday: schedule.saturday,
        sunday: schedule.sunday,
    }
}

fn parse_weekly_acm_budget(
    schedule: WeeklyAcmBudgetDto,
) -> acm_os_application::WeeklyAcmBudgetSchedule {
    acm_os_application::WeeklyAcmBudgetSchedule {
        monday: schedule.monday,
        tuesday: schedule.tuesday,
        wednesday: schedule.wednesday,
        thursday: schedule.thursday,
        friday: schedule.friday,
        saturday: schedule.saturday,
        sunday: schedule.sunday,
    }
}

fn today_entry_dto(entry: acm_os_application::TodaySnapshotEntry) -> TodayEntryDto {
    TodayEntryDto {
        entry_id: entry.entry_id,
        problem_id: entry.problem_id,
        problem_title: entry.problem_title,
        problem_rating: entry.problem_rating,
        review_attempt_id: entry.review_attempt_id,
        lane: today_lane_code(entry.lane).to_owned(),
        reason: today_reason_code(entry.reason).to_owned(),
        planning_cost_minutes: entry.planning_cost_minutes,
        position: entry.position,
        origin: today_origin_code(entry.origin).to_owned(),
        status: today_status_code(entry.status).to_owned(),
    }
}

fn today_replan_preview_dto(
    preview: acm_os_application::TodayReplanPreview,
) -> TodayReplanPreviewDto {
    TodayReplanPreviewDto {
        expected_snapshot: today_snapshot_dto(preview.expected_snapshot),
        proposed_budget_minutes: preview.proposed_budget_minutes,
        proposed_planned_minutes: preview.proposed_planned_minutes,
        proposed_over_budget_minutes: preview.proposed_over_budget_minutes,
        proposed_review_only_streak: preview.proposed_review_only_streak,
        entries: preview
            .entries
            .into_iter()
            .map(|entry| TodayReplanEntryDto {
                existing_entry_id: entry.existing_entry_id,
                problem_id: entry.problem_id,
                review_attempt_id: entry.review_attempt_id,
                lane: today_lane_code(entry.lane).to_owned(),
                reason: today_reason_code(entry.reason).to_owned(),
                planning_cost_minutes: entry.planning_cost_minutes,
                origin: today_origin_code(entry.origin).to_owned(),
                status: today_status_code(entry.status).to_owned(),
            })
            .collect(),
    }
}

fn today_extra_suggestions_preview_dto(
    preview: acm_os_application::TodayExtraSuggestionsPreview,
) -> TodayExtraSuggestionsPreviewDto {
    TodayExtraSuggestionsPreviewDto {
        expected_snapshot: today_snapshot_dto(preview.expected_snapshot),
        remaining_budget_minutes: preview.remaining_budget_minutes,
        suggestions: preview
            .suggestions
            .into_iter()
            .map(|suggestion| TodayExtraSuggestionDto {
                problem_id: suggestion.problem_id,
                problem_title: suggestion.problem_title,
                problem_rating: suggestion.problem_rating,
                review_attempt_id: suggestion.review_attempt_id,
                lane: today_lane_code(suggestion.lane).to_owned(),
                reason: today_reason_code(suggestion.reason).to_owned(),
                planning_cost_minutes: suggestion.planning_cost_minutes,
            })
            .collect(),
    }
}

fn parse_today_replan_preview(
    preview: TodayReplanPreviewDto,
) -> Result<acm_os_application::TodayReplanPreview, &'static str> {
    Ok(acm_os_application::TodayReplanPreview {
        expected_snapshot: parse_today_snapshot(preview.expected_snapshot)?,
        proposed_budget_minutes: preview.proposed_budget_minutes,
        proposed_planned_minutes: preview.proposed_planned_minutes,
        proposed_over_budget_minutes: preview.proposed_over_budget_minutes,
        proposed_review_only_streak: preview.proposed_review_only_streak,
        entries: preview
            .entries
            .into_iter()
            .map(|entry| {
                Ok(acm_os_application::TodayReplanEntry {
                    existing_entry_id: entry.existing_entry_id,
                    problem_id: entry.problem_id,
                    review_attempt_id: entry.review_attempt_id,
                    lane: parse_today_lane_code(&entry.lane)?,
                    reason: parse_today_reason_code(&entry.reason)?,
                    planning_cost_minutes: entry.planning_cost_minutes,
                    origin: parse_today_origin_code(&entry.origin)?,
                    status: parse_today_status_code(&entry.status)?,
                })
            })
            .collect::<Result<Vec<_>, &'static str>>()?,
    })
}

fn parse_today_extra_suggestions_preview(
    preview: TodayExtraSuggestionsPreviewDto,
) -> Result<acm_os_application::TodayExtraSuggestionsPreview, &'static str> {
    Ok(acm_os_application::TodayExtraSuggestionsPreview {
        expected_snapshot: parse_today_snapshot(preview.expected_snapshot)?,
        remaining_budget_minutes: preview.remaining_budget_minutes,
        suggestions: preview
            .suggestions
            .into_iter()
            .map(|suggestion| {
                Ok(acm_os_application::TodayExtraSuggestion {
                    problem_id: suggestion.problem_id,
                    problem_title: suggestion.problem_title,
                    problem_rating: suggestion.problem_rating,
                    review_attempt_id: suggestion.review_attempt_id,
                    lane: parse_today_lane_code(&suggestion.lane)?,
                    reason: parse_today_reason_code(&suggestion.reason)?,
                    planning_cost_minutes: suggestion.planning_cost_minutes,
                })
            })
            .collect::<Result<Vec<_>, &'static str>>()?,
    })
}

fn parse_today_snapshot(
    snapshot: TodaySnapshotDto,
) -> Result<acm_os_application::TodaySnapshot, &'static str> {
    Ok(acm_os_application::TodaySnapshot {
        plan_id: snapshot.plan_id,
        local_date: acm_os_domain::LocalDate::parse_iso(&snapshot.local_date)
            .map_err(|_| "invalid_today_snapshot")?,
        budget_minutes: snapshot.budget_minutes,
        planned_minutes: snapshot.planned_minutes,
        over_budget_minutes: snapshot.over_budget_minutes,
        review_only_streak: snapshot.review_only_streak,
        entries: snapshot
            .entries
            .into_iter()
            .map(|entry| {
                Ok(acm_os_application::TodaySnapshotEntry {
                    entry_id: entry.entry_id,
                    problem_id: entry.problem_id,
                    problem_title: entry.problem_title,
                    problem_rating: entry.problem_rating,
                    review_attempt_id: entry.review_attempt_id,
                    lane: parse_today_lane_code(&entry.lane)?,
                    reason: parse_today_reason_code(&entry.reason)?,
                    planning_cost_minutes: entry.planning_cost_minutes,
                    position: entry.position,
                    origin: parse_today_origin_code(&entry.origin)?,
                    status: parse_today_status_code(&entry.status)?,
                })
            })
            .collect::<Result<Vec<_>, &'static str>>()?,
    })
}

fn today_lane_code(value: acm_os_domain::TodayCandidateLane) -> &'static str {
    match value {
        acm_os_domain::TodayCandidateLane::CarryIn => "carryIn",
        acm_os_domain::TodayCandidateLane::Review => "review",
        acm_os_domain::TodayCandidateLane::Study => "study",
    }
}
fn parse_today_lane_code(value: &str) -> Result<acm_os_domain::TodayCandidateLane, &'static str> {
    match value {
        "carryIn" => Ok(acm_os_domain::TodayCandidateLane::CarryIn),
        "review" => Ok(acm_os_domain::TodayCandidateLane::Review),
        "study" => Ok(acm_os_domain::TodayCandidateLane::Study),
        _ => Err("invalid_today_snapshot"),
    }
}
fn today_reason_code(value: acm_os_domain::TodayCandidateReason) -> &'static str {
    match value {
        acm_os_domain::TodayCandidateReason::ContinueReview => "continueReview",
        acm_os_domain::TodayCandidateReason::ContinueLearning => "continueLearning",
        acm_os_domain::TodayCandidateReason::DueFirstColdStart => "dueFirstColdStart",
        acm_os_domain::TodayCandidateReason::DueLongTermReview => "dueLongTermReview",
        acm_os_domain::TodayCandidateReason::Relearn => "relearn",
        acm_os_domain::TodayCandidateReason::Upsolve => "upsolve",
    }
}
fn parse_today_reason_code(
    value: &str,
) -> Result<acm_os_domain::TodayCandidateReason, &'static str> {
    match value {
        "continueReview" => Ok(acm_os_domain::TodayCandidateReason::ContinueReview),
        "continueLearning" => Ok(acm_os_domain::TodayCandidateReason::ContinueLearning),
        "dueFirstColdStart" => Ok(acm_os_domain::TodayCandidateReason::DueFirstColdStart),
        "dueLongTermReview" => Ok(acm_os_domain::TodayCandidateReason::DueLongTermReview),
        "relearn" => Ok(acm_os_domain::TodayCandidateReason::Relearn),
        "upsolve" => Ok(acm_os_domain::TodayCandidateReason::Upsolve),
        _ => Err("invalid_today_snapshot"),
    }
}
fn today_origin_code(value: acm_os_application::TodayEntryOrigin) -> &'static str {
    match value {
        acm_os_application::TodayEntryOrigin::Auto => "auto",
        acm_os_application::TodayEntryOrigin::Manual => "manual",
    }
}
fn parse_today_origin_code(
    value: &str,
) -> Result<acm_os_application::TodayEntryOrigin, &'static str> {
    match value {
        "auto" => Ok(acm_os_application::TodayEntryOrigin::Auto),
        "manual" => Ok(acm_os_application::TodayEntryOrigin::Manual),
        _ => Err("invalid_today_snapshot"),
    }
}
fn today_status_code(value: acm_os_application::TodayEntryStatus) -> &'static str {
    match value {
        acm_os_application::TodayEntryStatus::NotStarted => "notStarted",
        acm_os_application::TodayEntryStatus::InProgress => "inProgress",
        acm_os_application::TodayEntryStatus::Completed => "completed",
        acm_os_application::TodayEntryStatus::Unavailable => "unavailable",
    }
}
fn parse_today_status_code(
    value: &str,
) -> Result<acm_os_application::TodayEntryStatus, &'static str> {
    match value {
        "notStarted" => Ok(acm_os_application::TodayEntryStatus::NotStarted),
        "inProgress" => Ok(acm_os_application::TodayEntryStatus::InProgress),
        "completed" => Ok(acm_os_application::TodayEntryStatus::Completed),
        "unavailable" => Ok(acm_os_application::TodayEntryStatus::Unavailable),
        _ => Err("invalid_today_snapshot"),
    }
}

fn today_error_code(error: acm_os_application::TodaySnapshotError) -> &'static str {
    match error {
        acm_os_application::TodaySnapshotError::PersistenceUnavailable => "today_unavailable",
        acm_os_application::TodaySnapshotError::IntegrityViolation => "today_integrity_violation",
        acm_os_application::TodaySnapshotError::InvalidReorder => "invalid_today_reorder",
        acm_os_application::TodaySnapshotError::InvalidTodayDone => "invalid_today_done",
        acm_os_application::TodaySnapshotError::InvalidExtraSuggestion => {
            "invalid_today_suggestion"
        }
        acm_os_application::TodaySnapshotError::StaleExtraSuggestions => "stale_today_suggestions",
        acm_os_application::TodaySnapshotError::StaleReplanPreview => "stale_today_replan",
        acm_os_application::TodaySnapshotError::Candidate(_)
        | acm_os_application::TodaySnapshotError::Ordering(_)
        | acm_os_application::TodaySnapshotError::Planning(_) => "today_planning_failed",
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupStatusDto {
    state: &'static str,
    schema_version: Option<i64>,
    recovery_reason: Option<&'static str>,
    supported_schema_version: Option<i64>,
    found_schema_version: Option<i64>,
}

#[tauri::command]
pub async fn startup_status(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<StartupStatusDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    Ok(startup_status_dto(database.status()))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppShellStatusDto {
    state: &'static str,
    recovery_reason: Option<&'static str>,
    supported_schema_version: Option<i64>,
    found_schema_version: Option<i64>,
    workspace: Option<WorkspaceStatusDto>,
}

#[tauri::command]
pub async fn app_shell_status(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<AppShellStatusDto, ()> {
    let manager = manager.inner().as_ref().map_err(|_| ())?;
    let database = manager.database(&vault_context).await.map_err(|_| ())?;
    let workspace = match database.status() {
        acm_os_application::StartupGateStatus::Ready { .. } => {
            acm_os_application::query_workspace_configuration(database.inner())
                .await
                .ok()
        }
        acm_os_application::StartupGateStatus::RecoveryRequired { .. } => None,
    };
    let destination =
        acm_os_application::select_startup_destination(database.status(), workspace.as_ref());
    Ok(app_shell_status_dto(destination, workspace))
}

fn app_shell_status_dto(
    destination: acm_os_application::StartupDestination,
    workspace: Option<acm_os_application::WorkspaceConfigurationStatus>,
) -> AppShellStatusDto {
    match destination {
        acm_os_application::StartupDestination::Recovery { reason } => {
            let (supported_schema_version, found_schema_version) = match &reason {
                acm_os_application::StartupRecoveryReason::UnsupportedSchema {
                    found,
                    supported,
                } => (Some(*supported), Some(*found)),
                _ => (None, None),
            };
            AppShellStatusDto {
                state: "recovery",
                recovery_reason: Some(reason.code()),
                supported_schema_version,
                found_schema_version,
                workspace: None,
            }
        }
        acm_os_application::StartupDestination::Setup => AppShellStatusDto {
            state: "setup",
            recovery_reason: None,
            supported_schema_version: None,
            found_schema_version: None,
            workspace: workspace.map(workspace_status_dto),
        },
        acm_os_application::StartupDestination::Normal => AppShellStatusDto {
            state: "normal",
            recovery_reason: None,
            supported_schema_version: None,
            found_schema_version: None,
            workspace: workspace.map(workspace_status_dto),
        },
    }
}

fn startup_status_dto(status: &acm_os_application::StartupGateStatus) -> StartupStatusDto {
    use acm_os_application::{StartupGateStatus, StartupRecoveryReason};

    match status {
        StartupGateStatus::Ready { schema_version } => StartupStatusDto {
            state: "ready",
            schema_version: Some(*schema_version),
            recovery_reason: None,
            supported_schema_version: Some(*schema_version),
            found_schema_version: None,
        },
        StartupGateStatus::RecoveryRequired { reason } => {
            let (supported_schema_version, found_schema_version) = match reason {
                StartupRecoveryReason::UnsupportedSchema { found, supported } => {
                    (Some(*supported), Some(*found))
                }
                _ => (None, None),
            };

            StartupStatusDto {
                state: "recoveryRequired",
                schema_version: None,
                recovery_reason: Some(reason.code()),
                supported_schema_version,
                found_schema_version,
            }
        }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceStatusDto {
    state: &'static str,
    active_vault_path: Option<String>,
    problem_root_path: Option<String>,
    knowledge_root_path: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceConfigurationInput {
    active_vault_path: String,
    problem_root_path: String,
    knowledge_root_path: String,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceConfigurationErrorDto {
    code: &'static str,
    field: Option<&'static str>,
}

#[tauri::command]
pub async fn workspace_status(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<WorkspaceStatusDto, WorkspaceConfigurationErrorDto> {
    let manager = manager.inner().as_ref().map_err(|e| WorkspaceConfigurationErrorDto { code: e.code(), field: None })?;
    let database = manager.database(&vault_context).await.map_err(|e| WorkspaceConfigurationErrorDto { code: e.code(), field: None })?;
    acm_os_application::query_workspace_configuration(database.inner())
        .await
        .map(workspace_status_dto)
        .map_err(workspace_error_dto)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualBackupPreviewDto {
    schema_version: i64,
    backup_directory: String,
    filename_prefix: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualBackupResultDto {
    path: String,
    schema_version: i64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInventoryEntryDto {
    path: String,
    category: String,
    size_bytes: u64,
    integrity_verified: bool,
    retention: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInventoryDto {
    entries: Vec<BackupInventoryEntryDto>,
    daily_keep: u32,
    weekly_keep: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemRestoreCandidatePreviewDto {
    source_path: String,
    schema_version: i64,
    supported_schema_version: i64,
    migration_required: bool,
    restores_system_facts: bool,
    overwrites_markdown: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemRestoreCandidateInput {
    source_path: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreIntentPreparationDto {
    staging_path: String,
    pre_restore_snapshot_path: String,
    candidate: SystemRestoreCandidatePreviewDto,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreDiagnosticsDto {
    pending_intent: bool,
    rollback_artifact_path: Option<String>,
    rollback_integrity_verified: Option<bool>,
    startup_state: &'static str,
    current_schema_version: Option<i64>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreRebuildPreviewDto {
    problem_binding_count: u64,
    knowledge_binding_count: u64,
    derived_relation_count: u64,
    revalidates_bindings: bool,
    rebuilds_derived_knowledge: bool,
    overwrites_markdown: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreBindingAnomalyDto {
    problem_id: i64,
    vault_relative_path: String,
    reason: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreProblemBindingValidationDto {
    total_count: u64,
    ready_count: u64,
    anomalies: Vec<PostRestoreBindingAnomalyDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreKnowledgeBindingValidationDto {
    total_count: u64,
    ready_count: u64,
    confirmed_deleted_count: u64,
    anomalies: Vec<PostRestoreKnowledgeBindingAnomalyDto>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreKnowledgeBindingAnomalyDto {
    knowledge_node_id: String,
    vault_relative_path: String,
    reason: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreRebuildPreconditionCheckDto {
    eligible: bool,
    blockers: Vec<String>,
    problem_binding_anomaly_count: u64,
    knowledge_binding_anomaly_count: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostRestoreRebuildApplyResultDto {
    knowledge_node_count: u64,
    relation_count: u64,
    location_anomaly_count: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticExportPreviewDto {
    output_directory: String,
    sections: Vec<String>,
    privacy_exclusions: Vec<String>,
    creates_files: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticExportResultDto {
    path: String,
    sections: Vec<String>,
}

#[tauri::command]
pub async fn preview_manual_backup(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<ManualBackupPreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::preview_manual_backup(database.inner())
        .await
        .map(|value| ManualBackupPreviewDto {
            schema_version: value.schema_version,
            backup_directory: value.backup_directory,
            filename_prefix: value.filename_prefix,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn create_manual_backup(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<ManualBackupResultDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_manual_backup(database.inner())
        .await
        .map(|value| ManualBackupResultDto {
            path: value.path,
            schema_version: value.schema_version,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn backup_inventory(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<BackupInventoryDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::backup_inventory(database.inner())
        .await
        .map(|value| BackupInventoryDto {
            entries: value
                .entries
                .into_iter()
                .map(|entry| BackupInventoryEntryDto {
                    path: entry.path,
                    category: entry.category,
                    size_bytes: entry.size_bytes,
                    integrity_verified: entry.integrity_verified,
                    retention: entry.retention,
                })
                .collect(),
            daily_keep: value.daily_keep,
            weekly_keep: value.weekly_keep,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn preview_system_restore_candidate(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: SystemRestoreCandidateInput,
) -> Result<SystemRestoreCandidatePreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::preview_system_restore_candidate(database.inner(), input.source_path)
        .await
        .map(|value| SystemRestoreCandidatePreviewDto {
            source_path: value.source_path,
            schema_version: value.schema_version,
            supported_schema_version: value.supported_schema_version,
            migration_required: value.migration_required,
            restores_system_facts: value.restores_system_facts,
            overwrites_markdown: value.overwrites_markdown,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn prepare_system_restore(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: SystemRestoreCandidateInput,
) -> Result<RestoreIntentPreparationDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::prepare_restore_intent(database.inner(), input.source_path)
        .await
        .map(|value| RestoreIntentPreparationDto {
            staging_path: value.staging_path,
            pre_restore_snapshot_path: value.pre_restore_snapshot_path,
            candidate: SystemRestoreCandidatePreviewDto {
                source_path: value.candidate.source_path,
                schema_version: value.candidate.schema_version,
                supported_schema_version: value.candidate.supported_schema_version,
                migration_required: value.candidate.migration_required,
                restores_system_facts: value.candidate.restores_system_facts,
                overwrites_markdown: value.candidate.overwrites_markdown,
            },
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn restart_for_pending_restore(
    app: tauri::AppHandle,
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    if !database.has_pending_restore_intent() {
        return Err("restore_intent_missing");
    }
    app.request_restart();
    Ok(())
}

#[tauri::command]
pub async fn restore_diagnostics(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<RestoreDiagnosticsDto, ()> {
    let manager = manager.inner().as_ref().map_err(|_| ())?;
    let database = manager.database(&vault_context).await.map_err(|_| ())?;
    let (startup_state, current_schema_version) = match database.status() {
        acm_os_application::StartupGateStatus::Ready { schema_version } => {
            ("ready", Some(*schema_version))
        }
        acm_os_application::StartupGateStatus::RecoveryRequired { .. } => {
            ("recoveryRequired", None)
        }
    };
    let diagnostics = database.inspect_restore_diagnostics().await;
    Ok(RestoreDiagnosticsDto {
        pending_intent: diagnostics.pending_intent,
        rollback_artifact_path: diagnostics.rollback_artifact_path,
        rollback_integrity_verified: diagnostics.rollback_integrity_verified,
        startup_state,
        current_schema_version,
    })
}

#[tauri::command]
pub async fn confirm_restore_rollback_cleanup(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    rollback_artifact_path: String,
) -> Result<(), &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    database
        .confirm_restore_rollback_cleanup(&rollback_artifact_path)
        .await
        .map_err(|error| match error {
            acm_os_infrastructure::RestoreRollbackCleanupError::Unavailable => {
                "restore_rollback_unavailable"
            }
            acm_os_infrastructure::RestoreRollbackCleanupError::PendingIntent => {
                "restore_intent_pending"
            }
            acm_os_infrastructure::RestoreRollbackCleanupError::InvalidPath => {
                "restore_rollback_invalid_path"
            }
            acm_os_infrastructure::RestoreRollbackCleanupError::IntegrityFailed => {
                "restore_rollback_integrity_failed"
            }
            acm_os_infrastructure::RestoreRollbackCleanupError::DeleteFailed => {
                "restore_rollback_delete_failed"
            }
        })
}

#[tauri::command]
pub async fn preview_post_restore_rebuild(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<PostRestoreRebuildPreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::preview_post_restore_rebuild(database.inner())
        .await
        .map(|value| PostRestoreRebuildPreviewDto {
            problem_binding_count: value.problem_binding_count,
            knowledge_binding_count: value.knowledge_binding_count,
            derived_relation_count: value.derived_relation_count,
            revalidates_bindings: value.revalidates_bindings,
            rebuilds_derived_knowledge: value.rebuilds_derived_knowledge,
            overwrites_markdown: value.overwrites_markdown,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn validate_post_restore_problem_bindings(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<PostRestoreProblemBindingValidationDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::validate_post_restore_problem_bindings(database.inner())
        .await
        .map(|value| PostRestoreProblemBindingValidationDto {
            total_count: value.total_count,
            ready_count: value.ready_count,
            anomalies: value
                .anomalies
                .into_iter()
                .map(|item| PostRestoreBindingAnomalyDto {
                    problem_id: item.problem_id,
                    vault_relative_path: item.vault_relative_path,
                    reason: item.reason,
                })
                .collect(),
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn validate_post_restore_knowledge_bindings(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<PostRestoreKnowledgeBindingValidationDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::validate_post_restore_knowledge_bindings(database.inner())
        .await
        .map(|value| PostRestoreKnowledgeBindingValidationDto {
            total_count: value.total_count,
            ready_count: value.ready_count,
            confirmed_deleted_count: value.confirmed_deleted_count,
            anomalies: value
                .anomalies
                .into_iter()
                .map(|item| PostRestoreKnowledgeBindingAnomalyDto {
                    knowledge_node_id: item.knowledge_node_id,
                    vault_relative_path: item.vault_relative_path,
                    reason: item.reason,
                })
                .collect(),
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn check_post_restore_rebuild_preconditions(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<PostRestoreRebuildPreconditionCheckDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::check_post_restore_rebuild_preconditions(database.inner())
        .await
        .map(|value| PostRestoreRebuildPreconditionCheckDto {
            eligible: value.eligible,
            blockers: value.blockers,
            problem_binding_anomaly_count: value.problem_binding_anomaly_count,
            knowledge_binding_anomaly_count: value.knowledge_binding_anomaly_count,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn apply_post_restore_rebuild(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<PostRestoreRebuildApplyResultDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::apply_post_restore_rebuild(database.inner())
        .await
        .map(|value| PostRestoreRebuildApplyResultDto {
            knowledge_node_count: value.knowledge_node_count,
            relation_count: value.relation_count,
            location_anomaly_count: value.location_anomaly_count,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn preview_diagnostic_export(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<DiagnosticExportPreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::preview_diagnostic_export(database.inner())
        .await
        .map(|value| DiagnosticExportPreviewDto {
            output_directory: value.output_directory,
            sections: value.sections,
            privacy_exclusions: value.privacy_exclusions,
            creates_files: value.creates_files,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn create_diagnostic_export(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<DiagnosticExportResultDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_diagnostic_export(database.inner())
        .await
        .map(|value| DiagnosticExportResultDto {
            path: value.path,
            sections: value.sections,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn create_weekly_backup(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<ManualBackupResultDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::create_weekly_backup(database.inner())
        .await
        .map(|value| ManualBackupResultDto {
            path: value.path,
            schema_version: value.schema_version,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRetentionPreviewDto {
    protected_paths: Vec<String>,
    prune_candidate_paths: Vec<String>,
    daily_keep: u32,
    weekly_keep: u32,
}

#[tauri::command]
pub async fn preview_backup_retention(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
) -> Result<BackupRetentionPreviewDto, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::preview_backup_retention(database.inner())
        .await
        .map(|value| BackupRetentionPreviewDto {
            protected_paths: value.protected_paths,
            prune_candidate_paths: value.prune_candidate_paths,
            daily_keep: value.daily_keep,
            weekly_keep: value.weekly_keep,
        })
        .map_err(acm_os_application::ManualBackupError::code)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRetentionApplyInput {
    paths: Vec<String>,
}

#[tauri::command]
pub async fn apply_backup_retention(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    input: BackupRetentionApplyInput,
) -> Result<u64, &'static str> {
    let manager = manager.inner().as_ref().map_err(|e| e.code())?;
    let database = manager.database(&vault_context).await.map_err(|e| e.code())?;
    acm_os_application::apply_backup_retention(database.inner(), input.paths)
        .await
        .map_err(acm_os_application::ManualBackupError::code)
}

#[tauri::command]
pub async fn configure_workspace(
    manager: tauri::State<'_, crate::vault_ipc::DesktopVaultManager>,
    vault_context: acm_os_infrastructure::vault_manager::VaultContext,
    watcher: tauri::State<'_, crate::vault_watcher::VaultWatcher>,
    app: tauri::AppHandle,
    draft: WorkspaceConfigurationInput,
) -> Result<WorkspaceStatusDto, WorkspaceConfigurationErrorDto> {
    let manager = manager.inner().as_ref().map_err(|e| WorkspaceConfigurationErrorDto { code: e.code(), field: None })?;
    let database = manager.database(&vault_context).await.map_err(|e| WorkspaceConfigurationErrorDto { code: e.code(), field: None })?;
    if std::fs::canonicalize(&draft.active_vault_path).ok().as_deref() != Some(std::path::Path::new(database.root_path())) {
        return Err(WorkspaceConfigurationErrorDto { code: "vault_root_mismatch", field: Some("active_vault") });
    }
    let configuration = acm_os_application::configure_workspace(
        database.inner(),
        acm_os_application::WorkspaceConfigurationDraft {
            active_vault_path: draft.active_vault_path,
            problem_root_path: draft.problem_root_path,
            knowledge_root_path: draft.knowledge_root_path,
        },
    )
    .await
    .map_err(workspace_error_dto)?;

    let _ = watcher.watch(configuration.active_vault_path(), app);

    Ok(workspace_status_dto(
        acm_os_application::WorkspaceConfigurationStatus::Configured(configuration),
    ))
}

fn workspace_status_dto(
    status: acm_os_application::WorkspaceConfigurationStatus,
) -> WorkspaceStatusDto {
    match status {
        acm_os_application::WorkspaceConfigurationStatus::Unconfigured => WorkspaceStatusDto {
            state: "unconfigured",
            active_vault_path: None,
            problem_root_path: None,
            knowledge_root_path: None,
        },
        acm_os_application::WorkspaceConfigurationStatus::Configured(configuration) => {
            WorkspaceStatusDto {
                state: "configured",
                active_vault_path: Some(configuration.active_vault_path().to_owned()),
                problem_root_path: Some(configuration.problem_root_path().to_owned()),
                knowledge_root_path: Some(configuration.knowledge_root_path().to_owned()),
            }
        }
    }
}

fn workspace_error_dto(
    error: acm_os_application::WorkspaceConfigurationError,
) -> WorkspaceConfigurationErrorDto {
    WorkspaceConfigurationErrorDto {
        code: error.code(),
        field: error.field().map(|field| field.code()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn original_url_validation_accepts_web_sources_and_rejects_non_web_targets() {
        for raw in [
            "https://codeforces.com/gym/702542/problem/A",
            "https://codeforces.com/contest/1979/problem/A",
            "https://www.luogu.com.cn/problem/P1001",
            "http://poj.org/problem?id=1000",
        ] {
            assert!(super::validated_original_url(raw).is_ok(), "{raw}");
        }
        for raw in [
            "javascript:alert(1)", "file:///C:/Windows/test.txt", "obsidian://open",
            "acmos://local-problem/1", "https://user:password@example.com/a",
            "https://codeforces.com/a\nb", "https://codeforces.com/a b", "invalid", "",
        ] {
            assert_eq!(super::validated_original_url(raw), Err("unsafe_external_url"), "{raw}");
        }
    }

    use acm_os_application::{
        ActiveReviewCycle, KnownMarkdownSection, LocalStatementAsset, MarkdownParseWarning,
        PersonalNoteBinding, PersonalNoteReadState, ProblemIdentityType, ProblemLifecycleState,
        ProblemMarkdownProjection, RevealedReviewHelp, ReviewFocusView, ReviewHelpDrawerView,
        ReviewHelpItem, SolutionRoute, StartupDestination, StartupGateStatus,
        StartupRecoveryReason, WorkspaceConfiguration, WorkspaceConfigurationError,
        WorkspaceConfigurationStatus, WorkspacePathField,
    };
    use serde_json::json;

    use super::{
        app_shell_status_dto, classify_obsidian_cli_failure, command_output_with_timeout,
        contest_library_error_code, contest_library_placement_dto, contest_library_scope,
        contest_library_series_filter, contest_shelf_item_dto, knowledge_index_error_code,
        knowledge_understanding_dto, knowledge_understanding_level, map_obsidian_command_error,
        normalize_windows_verbatim_path, obsidian_cli_candidates_from_sources,
        obsidian_cli_response_is_success, obsidian_graph_args, obsidian_open_uri,
        obsidian_vault_name, obsidian_vault_uri, parse_review_completion_input,
        personal_note_read_state_dto, problem_lifecycle_state_dto, redemption_disposition,
        redemption_history_item_dto, redemption_result_dto, refund_disposition, refund_result_dto,
        revealed_review_help_dto, review_action_dto, review_focus_dto, review_help_drawer_dto,
        reward_account_summary_dto, startup_status_dto, validate_reward_intent_id,
        workspace_error_dto, workspace_status_dto, CanonicalProblemDetailDto, CommandOutputError,
        CompleteReviewInput, ContestLibraryScopeDto, ContestLibrarySeriesFilterDto,
        LightweightProblemDetailDto, ObsidianGraphCommandError, ObsidianGraphOpenResult,
        PersonalNoteRelocationCandidateDto, ProblemLifecycleStateDto, ReviewFailureReasonInput,
        StatementReadStateDto, TodayExtraSuggestionsPreviewDto, TodayReplanPreviewDto,
    };

    #[test]
    fn reward_account_and_custom_reward_dtos_preserve_frontend_contract() {
        let account = reward_account_summary_dto(acm_os_application::RewardAccountSummary {
            xp_balance: 42,
            coin_balance: 17,
            level: 3,
        });
        assert_eq!(
            serde_json::to_value(account).unwrap(),
            json!({"xp":42,"coin":17,"level":3})
        );
        let reward = super::custom_reward_summary_dto(acm_os_application::CustomRewardSummary {
            custom_reward_id: "reward".into(),
            name: "Coffee".into(),
            coin_cost: 25,
            status: acm_os_application::CustomRewardStatus::Active,
        });
        assert_eq!(
            serde_json::to_value(reward).unwrap()["customRewardId"],
            "reward"
        );
    }

    #[test]
    fn reward_dispositions_and_intent_validation_have_stable_codes() {
        assert_eq!(
            redemption_disposition(acm_os_application::RedemptionDisposition::Processed),
            "processed"
        );
        assert_eq!(
            refund_disposition(acm_os_application::RefundDisposition::AlreadyRefunded),
            "alreadyRefunded"
        );
        assert_eq!(
            validate_reward_intent_id("018f0d8e-4a5b-7c6d-8e9f-0123456789ab"),
            Ok(())
        );
        assert_eq!(validate_reward_intent_id("short"), Err("invalid_identity"));
    }

    #[test]
    fn codeforces_problem_identity_preserves_legacy_ipc_compatibility() {
        let problem =
            super::codeforces_problem_identity(1979, "A".to_owned()).expect("legacy IPC identity");
        assert_eq!(problem.contest().platform().as_str(), "codeforces");
        assert_eq!(problem.contest().external_contest_key().as_str(), "1979");
        assert_eq!(problem.external_problem_key(), "A");
        assert_eq!(
            super::codeforces_problem_identity(0, "A".to_owned()),
            Err("invalid_problem_identity")
        );
        assert_eq!(
            super::codeforces_problem_identity(1979, "a".to_owned()),
            Err("invalid_problem_identity")
        );
    }

    #[test]
    fn canonical_problem_id_validation_accepts_only_positive_numeric_ids() {
        assert_eq!(
            super::validate_internal_problem_id("42"),
            Ok("42".to_owned())
        );
        for value in ["0", "-1", "abc"] {
            assert_eq!(
                super::validate_internal_problem_id(value),
                Err("invalid_problem_id")
            );
        }
    }

    #[test]
    fn update_problem_input_rejects_readonly_and_invalid_fields() {
        for json in [
            r#"{"target":{"problemId":"42"},"title":"B","sourceUrl":"https://example.test","rating":-1}"#,
            r#"{"target":{"problemId":"42"},"title":"B","sourceUrl":"https://example.test","rating":1.5}"#,
            r#"{"target":{"problemId":"42"},"title":"B","sourceUrl":"https://example.test","rating":4294967296}"#,
            r#"{"target":{"problemId":"42"},"title":"B","sourceUrl":"https://example.test","createdAtUtc":"changed"}"#,
            r#"{"target":{"problemId":"42","contestBindingId":1},"title":"B","sourceUrl":"https://example.test"}"#,
        ] {
            assert!(serde_json::from_str::<super::UpdateProblemInput>(json).is_err(), "{json}");
        }
        let input: super::UpdateProblemInput = serde_json::from_str(r#"{"target":{"problemId":"42"},"title":"B","sourceUrl":"https://example.test","rating":null}"#).unwrap();
        assert!(input.target.target().is_ok());
    }

    #[test]
    fn delete_problem_input_requires_one_valid_identity() {
        use super::ProblemIdentityInput;
        for json in [r#"{}"#, r#"{"problemId":"0"}"#, r#"{"problemId":"-1"}"#,
            r#"{"problemId":"abc"}"#, r#"{"contestId":1979}"#,
            r#"{"contestId":0,"index":"A"}"#,
            r#"{"problemId":"42","contestId":1979,"index":"A"}"#] {
            assert!(serde_json::from_str::<ProblemIdentityInput>(json).unwrap().target().is_err(), "{json}");
        }
        for json in [r#"{"problemId":"42"}"#, r#"{"contestId":1979,"index":"A"}"#] {
            assert!(serde_json::from_str::<ProblemIdentityInput>(json).unwrap().target().is_ok());
        }
    }

    #[test]
    fn canonical_problem_detail_ipc_contract_has_no_external_alias_fields() {
        let dto = CanonicalProblemDetailDto {
            problem_id: "42".to_owned(),
            title: "Opaque alias problem".to_owned(),
            rating: Some(1800),
            source_url: "https://example.test/problem".to_owned(),
            statement: StatementReadStateDto::Pending,
            identity_type: "personal",
            personal_note: None,
            lifecycle: ProblemLifecycleStateDto {
                learning_status: "learning",
                learning_status_since_utc: "2026-08-23T00:00:00Z".to_owned(),
                next_review_due_local_date: None,
                available_actions: Vec::new(),
            },
            review_action: Some("continueReview"),
        };
        let value = serde_json::to_value(dto).expect("serialize canonical detail");
        assert_eq!(value["problemId"], "42");
        assert!(value.get("contestId").is_none());
        assert!(value.get("index").is_none());
    }

    #[test]
    fn canonical_mutation_dtos_are_alias_free() {
        let review = super::CanonicalReviewHistoryDto {
            problem_id: "42".to_owned(),
            historical_best_review: None,
            mastery: super::ProblemMasteryProjectionDto {
                current: super::ProblemMasteryEvidenceDto {
                    recalls_problem: false,
                    multiple_solutions_clear: false,
                    knowledge_understood: false,
                    implementation_fluent: false,
                    can_adapt_or_create: false,
                    transfer_solved_independently: false,
                },
                historical_thoroughly_digested: false,
                first_thoroughly_digested_local_date: None,
            },
            attempts: Vec::new(),
        };
        let knowledge = super::CanonicalKnowledgeCandidateDto {
            problem_id: "42".to_owned(),
            fingerprint: "fp".to_owned(),
            target_ref: "Basics".to_owned(),
            disposition: "pending",
            knowledge_node_id: None,
        };
        let review = serde_json::to_value(review).expect("review dto");
        let knowledge = serde_json::to_value(knowledge).expect("knowledge dto");
        assert!(review.get("contestId").is_none() && review.get("index").is_none());
        assert!(knowledge.get("contestId").is_none() && knowledge.get("index").is_none());
        assert_eq!(review["problemId"], "42");
        assert_eq!(knowledge["problemId"], "42");
    }

    #[test]
    fn serializes_ready_startup_contract() {
        let dto = startup_status_dto(&StartupGateStatus::Ready { schema_version: 1 });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize ready startup status"),
            json!({
                "state": "ready",
                "schemaVersion": 1,
                "recoveryReason": null,
                "supportedSchemaVersion": 1,
                "foundSchemaVersion": null
            })
        );
    }

    #[test]
    fn contest_library_ipc_contract_uses_camel_case_tagged_filters_and_stable_errors() {
        let series: ContestLibrarySeriesFilterDto = serde_json::from_value(json!({
            "kind": "exact",
            "seriesId": 42
        }))
        .expect("deserialize exact series filter");
        assert_eq!(
            contest_library_series_filter(series),
            Ok(acm_os_application::ContestLibrarySeriesFilter::Exact(42))
        );

        let scope: ContestLibraryScopeDto = serde_json::from_value(json!({
            "kind": "family",
            "familyId": 3,
            "series": { "kind": "exact", "seriesId": 42 },
            "year": { "kind": "exact", "yearId": 17 }
        }))
        .expect("deserialize family scope");
        assert_eq!(
            contest_library_scope(scope),
            Ok(acm_os_application::ContestLibraryScope::Family {
                family_id: 3,
                series: acm_os_application::ContestLibrarySeriesFilter::Exact(42),
                year: acm_os_application::ContestLibraryYearFilter::Exact(17),
            })
        );

        let placement = contest_library_placement_dto(acm_os_application::ContestPlacement {
            placement_id: 9,
            family_id: 3,
            family_name: "Codeforces".to_owned(),
            series_id: None,
            series_name: None,
            year_id: Some(17),
            year: Some(2026),
            ordinal: None,
        });
        assert_eq!(
            serde_json::to_value(placement).expect("serialize placement DTO"),
            json!({
                "placementId": 9,
                "familyId": 3,
                "familyName": "Codeforces",
                "seriesId": null,
                "seriesName": null,
                "yearId": 17,
                "year": 2026,
                "ordinal": null
            })
        );

        let shelf = contest_shelf_item_dto(acm_os_application::ContestShelfItem {
            contest: acm_os_domain::CodeforcesContestIdentity::new(1979).expect("contest identity"),
            title: "Round".to_owned(),
            archive_year: Some(2026),
            placements: vec![
                acm_os_application::ContestPlacement {
                    placement_id: 10,
                    family_id: 3,
                    family_name: "Codeforces".to_owned(),
                    series_id: Some(7),
                    series_name: Some("Summer".to_owned()),
                    year_id: None,
                    year: None,
                    ordinal: Some(1),
                },
                acm_os_application::ContestPlacement {
                    placement_id: 11,
                    family_id: 4,
                    family_name: "XCPC".to_owned(),
                    series_id: None,
                    series_name: None,
                    year_id: Some(17),
                    year: Some(2026),
                    ordinal: None,
                },
            ],
            import_status: acm_os_application::ContestImportStatus::Complete,
            problem_count: 2,
            missing_snapshot_count: 0,
            archived: true,
        });
        assert_eq!(
            serde_json::to_value(shelf).expect("serialize shelf DTO"),
            json!({
                "contestId": 1979,
                "title": "Round",
                "archiveYear": 2026,
                "placements": [
                    {
                        "placementId": 10,
                        "familyId": 3,
                        "familyName": "Codeforces",
                        "seriesId": 7,
                        "seriesName": "Summer",
                        "yearId": null,
                        "year": null,
                        "ordinal": 1
                    },
                    {
                        "placementId": 11,
                        "familyId": 4,
                        "familyName": "XCPC",
                        "seriesId": null,
                        "seriesName": null,
                        "yearId": 17,
                        "year": 2026,
                        "ordinal": null
                    }
                ],
                "importStatus": "complete",
                "problemCount": 2,
                "missingSnapshotCount": 0,
                "archived": true
            })
        );

        assert_eq!(
            contest_library_error_code(acm_os_application::ContestLibraryError::InvalidName),
            "invalid_name"
        );
        assert_eq!(
            contest_library_error_code(acm_os_application::ContestLibraryError::DuplicatePlacement),
            "duplicate_placement"
        );
        assert_eq!(
            contest_library_error_code(
                acm_os_application::ContestLibraryError::SeriesFamilyMismatch
            ),
            "series_family_mismatch"
        );
        assert_eq!(
            contest_library_error_code(acm_os_application::ContestLibraryError::PlacementNotFound),
            "placement_not_found"
        );
    }

    #[test]
    fn today_preview_contracts_round_trip_through_camel_case_json() {
        let snapshot = json!({
            "planId": "plan-1", "localDate": "2026-08-12", "budgetMinutes": 120,
            "plannedMinutes": 60, "overBudgetMinutes": 0, "reviewOnlyStreak": 0,
            "entries": [{
                "entryId": "entry-1", "problemId": "7", "problemTitle": "Alpha",
                "problemRating": 1200, "reviewAttemptId": null,
                "lane": "study", "reason": "upsolve", "planningCostMinutes": 60,
                "position": 0, "origin": "auto", "status": "completed"
            }]
        });
        let replan_json = json!({
            "expectedSnapshot": snapshot.clone(), "proposedBudgetMinutes": 90,
            "proposedPlannedMinutes": 60, "proposedOverBudgetMinutes": 0,
            "proposedReviewOnlyStreak": 0,
            "entries": [{
                "existingEntryId": "entry-1", "problemId": "7", "reviewAttemptId": null,
                "lane": "study", "reason": "upsolve", "planningCostMinutes": 60,
                "origin": "auto", "status": "completed"
            }]
        });
        let replan: TodayReplanPreviewDto =
            serde_json::from_value(replan_json.clone()).expect("deserialize replan preview");
        assert_eq!(
            serde_json::to_value(replan).expect("serialize replan preview"),
            replan_json
        );

        let suggestions_json = json!({
            "expectedSnapshot": snapshot, "remainingBudgetMinutes": 60,
            "suggestions": [{
                "problemId": "8", "problemTitle": "Beta", "problemRating": null,
                "reviewAttemptId": null, "lane": "study",
                "reason": "relearn", "planningCostMinutes": 60
            }]
        });
        let suggestions: TodayExtraSuggestionsPreviewDto =
            serde_json::from_value(suggestions_json.clone())
                .expect("deserialize suggestions preview");
        assert_eq!(
            serde_json::to_value(suggestions).expect("serialize suggestions preview"),
            suggestions_json
        );
    }

    #[test]
    fn serializes_recovery_startup_contract() {
        let dto = startup_status_dto(&StartupGateStatus::RecoveryRequired {
            reason: StartupRecoveryReason::MigrationFailed,
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize recovery startup status"),
            json!({
                "state": "recoveryRequired",
                "schemaVersion": null,
                "recoveryReason": "migration_failed",
                "supportedSchemaVersion": null,
                "foundSchemaVersion": null
            })
        );
    }

    #[test]
    fn serializes_unresolved_critical_operation_startup_contract() {
        let dto = startup_status_dto(&StartupGateStatus::RecoveryRequired {
            reason: StartupRecoveryReason::UnresolvedCriticalOperation,
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize critical operation recovery status"),
            json!({
                "state": "recoveryRequired",
                "schemaVersion": null,
                "recoveryReason": "unresolved_critical_operation",
                "supportedSchemaVersion": null,
                "foundSchemaVersion": null
            })
        );
    }

    #[test]
    fn serializes_unsupported_schema_contract() {
        let dto = startup_status_dto(&StartupGateStatus::RecoveryRequired {
            reason: StartupRecoveryReason::UnsupportedSchema {
                found: 4,
                supported: 1,
            },
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize unsupported schema status"),
            json!({
                "state": "recoveryRequired",
                "schemaVersion": null,
                "recoveryReason": "unsupported_schema",
                "supportedSchemaVersion": 1,
                "foundSchemaVersion": 4
            })
        );
    }

    #[test]
    fn serializes_workspace_status_contract() {
        let (vault, problem_root, knowledge_root) = if cfg!(windows) {
            ("C:\\Vault", "C:\\Vault\\Problems", "C:\\Vault\\Knowledge")
        } else {
            ("/Vault", "/Vault/Problems", "/Vault/Knowledge")
        };
        let dto = workspace_status_dto(WorkspaceConfigurationStatus::Configured(
            WorkspaceConfiguration::from_resolved(
                vault.to_owned(),
                problem_root.to_owned(),
                knowledge_root.to_owned(),
            )
            .expect("valid resolved workspace"),
        ));
        assert_eq!(
            serde_json::to_value(dto).expect("serialize workspace status"),
            json!({
                "state": "configured",
                "activeVaultPath": vault,
                "problemRootPath": problem_root,
                "knowledgeRootPath": knowledge_root
            })
        );
    }

    #[test]
    fn serializes_workspace_validation_error_contract() {
        let dto = workspace_error_dto(WorkspaceConfigurationError::RootOutsideVault {
            field: WorkspacePathField::KnowledgeRoot,
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize workspace error"),
            json!({
                "code": "root_outside_vault",
                "field": "knowledge_root"
            })
        );
    }

    #[test]
    fn serializes_problem_detail_without_source_html() {
        let dto = LightweightProblemDetailDto {
            contest_id: 1979,
            index: "A".to_owned(),
            title: "Problem A".to_owned(),
            rating: Some(800),
            source_url: "https://codeforces.com/contest/1979/problem/A".to_owned(),
            statement: StatementReadStateDto::Ready {
                sanitized_html: "<p>safe local statement</p>".to_owned(),
            },
            identity_type: "lightweight",
            personal_note: None,
            lifecycle: ProblemLifecycleStateDto {
                learning_status: "unstarted",
                learning_status_since_utc: "2026-08-11T00:00:00.000Z".to_owned(),
                next_review_due_local_date: None,
                available_actions: Vec::new(),
            },
            review_action: None,
        };
        assert_eq!(
            serde_json::to_value(dto).expect("serialize problem detail"),
            json!({
                "contestId": 1979,
                "index": "A",
                "title": "Problem A",
                "rating": 800,
                "sourceUrl": "https://codeforces.com/contest/1979/problem/A",
                "statement": {
                    "state": "ready",
                    "sanitizedHtml": "<p>safe local statement</p>"
                },
                "identityType": "lightweight",
                "personalNote": null,
                "lifecycle": {
                    "learningStatus": "unstarted",
                    "learningStatusSinceUtc": "2026-08-11T00:00:00.000Z",
                    "nextReviewDueLocalDate": null,
                    "availableActions": []
                },
                "reviewAction": null
            })
        );
    }

    #[test]
    fn lifecycle_dto_exposes_backend_actions_and_local_date_due() {
        let dto = problem_lifecycle_state_dto(ProblemLifecycleState {
            identity_type: ProblemIdentityType::Personal,
            learning_status: acm_os_domain::LearningStatus::WaitingColdStart,
            learning_status_since_utc: "2026-08-11T00:00:00.000Z".to_owned(),
            active_review_cycle: Some(ActiveReviewCycle {
                cycle_number: 1,
                stage: 0,
                schedule_rule_version: 1,
                next_due_local_date: acm_os_domain::LocalDate::parse_iso("2026-08-14")
                    .expect("local date"),
            }),
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize lifecycle"),
            json!({
                "learningStatus": "waitingColdStart",
                "learningStatusSinceUtc": "2026-08-11T00:00:00.000Z",
                "nextReviewDueLocalDate": "2026-08-14",
                "availableActions": ["withdrawUnderstood", "stopLearning"]
            })
        );
    }

    #[test]
    fn review_contract_exposes_attempt_metadata_and_only_focus_statement_data() {
        let due = acm_os_domain::LocalDate::parse_iso("2026-08-14").expect("due");
        let lifecycle = ProblemLifecycleState {
            identity_type: ProblemIdentityType::Personal,
            learning_status: acm_os_domain::LearningStatus::WaitingColdStart,
            learning_status_since_utc: "2026-08-11T00:00:00.000Z".to_owned(),
            active_review_cycle: Some(ActiveReviewCycle {
                cycle_number: 1,
                stage: 0,
                schedule_rule_version: 1,
                next_due_local_date: due,
            }),
        };
        assert_eq!(
            review_action_dto(&lifecycle, Some(due)),
            Some("startReview")
        );
        assert_eq!(
            review_action_dto(
                &lifecycle,
                Some(acm_os_domain::LocalDate::parse_iso("2026-08-13").expect("early")),
            ),
            Some("earlyCheck")
        );

        let dto = review_focus_dto(ReviewFocusView {
            attempt: acm_os_application::CanonicalReviewAttempt {
                attempt_id: "018f0d8e-4a5b-7c6d-8e9f-0123456789ab".to_owned(),
                problem_id: "42".to_owned(),
                attempt_type: acm_os_domain::ReviewAttemptType::FirstColdStart,
                scheduled_due_local_date: due,
                started_early: false,
                judgement_rule_version: 1,
                started_at_utc: "2026-08-14T00:00:00.000Z".to_owned(),
            },
            title: "Problem A".to_owned(),
            source_url: "https://codeforces.com/contest/1979/problem/A".to_owned(),
            statement_sanitized_html: "<p>statement only</p>".to_owned(),
            statement_assets: vec![LocalStatementAsset {
                local_ref: "acm-os-asset://sample".to_owned(),
                media_type: "image/png".to_owned(),
                bytes: vec![1, 2, 3],
            }],
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize focus"),
            json!({
                "attempt": {
                    "attemptId": "018f0d8e-4a5b-7c6d-8e9f-0123456789ab",
                    "problemId": "42",
                    "attemptType": "firstColdStart",
                    "scheduledDueLocalDate": "2026-08-14",
                    "startedEarly": false,
                    "judgementRuleVersion": 1,
                    "startedAtUtc": "2026-08-14T00:00:00.000Z"
                },
                "title": "Problem A",
                "sourceUrl": "https://codeforces.com/contest/1979/problem/A",
                "statementSanitizedHtml": "<p>statement only</p>",
                "statementAssets": [{
                    "localRef": "acm-os-asset://sample",
                    "mediaType": "image/png",
                    "bytes": [1, 2, 3]
                }]
            })
        );
    }

    #[test]
    fn review_help_contract_exposes_no_content_before_reveal() {
        let drawer = review_help_drawer_dto(ReviewHelpDrawerView {
            attempt_id: "018f0d8e-4a5b-7c6d-8e9f-0123456789ab".to_owned(),
            items: vec![ReviewHelpItem {
                level: acm_os_domain::ReviewHelpLevel::Hints,
                available: true,
                revealed_at_utc: None,
            }],
        });
        assert_eq!(
            serde_json::to_value(drawer).expect("serialize drawer"),
            json!({
                "attemptId": "018f0d8e-4a5b-7c6d-8e9f-0123456789ab",
                "items": [{
                    "level": 2,
                    "consequence": "partial_at_best",
                    "available": true,
                    "revealedAtUtc": null
                }]
            })
        );
        let revealed = revealed_review_help_dto(RevealedReviewHelp {
            event_id: "018f0d8e-4a5b-7c6d-8e9f-0123456789ac".to_owned(),
            attempt_id: "018f0d8e-4a5b-7c6d-8e9f-0123456789ab".to_owned(),
            level: acm_os_domain::ReviewHelpLevel::FullSolution,
            title: "Full solution".to_owned(),
            content_markdown: "## 题解\nanswer".to_owned(),
            source_digest: "a".repeat(64),
            revealed_at_utc: "2026-08-14T00:00:00.000Z".to_owned(),
        });
        assert_eq!(
            serde_json::to_value(revealed).expect("serialize revealed help"),
            json!({
                "eventId": "018f0d8e-4a5b-7c6d-8e9f-0123456789ac",
                "attemptId": "018f0d8e-4a5b-7c6d-8e9f-0123456789ab",
                "level": 5,
                "consequence": "fail_only",
                "title": "Full solution",
                "contentMarkdown": "## 题解\nanswer",
                "sourceDigest": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "revealedAtUtc": "2026-08-14T00:00:00.000Z"
            })
        );
    }

    #[test]
    fn completion_contract_accepts_facts_without_accepting_a_user_selected_judgement() {
        let (attempt_id, input) = parse_review_completion_input(CompleteReviewInput {
            attempt_id: "018f0d8e-4a5b-7c6d-8e9f-0123456789ab".to_owned(),
            final_ac: true,
            first_submission_result: "wrongAnswer".to_owned(),
            first_submission_other: None,
            final_result: "accepted".to_owned(),
            final_result_other: None,
            total_submissions: 2,
            idea_independent: false,
            implementation_independent: true,
            debug_independence: "independent".to_owned(),
            external_help: "none".to_owned(),
            failure_reasons: vec![ReviewFailureReasonInput {
                code: "keyPropertyBlocked".to_owned(),
                other_text: None,
            }],
        })
        .expect("valid completion facts");
        assert_eq!(attempt_id, "018f0d8e-4a5b-7c6d-8e9f-0123456789ab");
        assert!(!input.idea_independent);
        assert_eq!(input.total_submissions, 2);
        assert_eq!(
            input.failure_reasons,
            [acm_os_application::ReviewFailureReason::KeyPropertyBlocked]
        );
    }

    #[test]
    fn serializes_markdown_projection_contract() {
        let dto = personal_note_read_state_dto(PersonalNoteReadState::Ready {
            binding: PersonalNoteBinding {
                vault_relative_path: "Archive/note.md".to_owned(),
                content_digest: "abc123".to_owned(),
                windows_file_key: None,
            },
            relocated: true,
            projection: ProblemMarkdownProjection {
                content_digest: "abc123".to_owned(),
                introduction_html: "<p>题意</p>".to_owned(),
                document_sections: vec![],
                known_sections: vec![KnownMarkdownSection {
                    name: "题解".to_owned(),
                    start_offset: 10,
                    end_offset: 42,
                }],
                solution_routes: vec![SolutionRoute {
                    name: "Route ×".to_owned(),
                    start_offset: 18,
                    end_offset: 42,
                    content_markdown: "body".to_owned(),
                    content_html: "<p>body</p>".to_owned(),
                }],
                warnings: vec![MarkdownParseWarning::DuplicateKnownSection {
                    name: "题解".to_owned(),
                    count: 2,
                }],
            },
        });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize Markdown projection"),
            json!({
                "state": "ready",
                "vaultRelativePath": "Archive/note.md",
                "relocated": true,
                "projection": {
                    "contentDigest": "abc123",
                    "introductionHtml": "<p>题意</p>",
                    "documentSections": [],
                    "knownSections": [{ "name": "题解", "startOffset": 10, "endOffset": 42 }],
                    "solutionRoutes": [{ "name": "Route ×", "startOffset": 18, "endOffset": 42, "contentMarkdown": "body", "contentHtml": "<p>body</p>" }],
                    "warnings": [{ "code": "duplicate_known_section", "name": "题解", "count": 2 }]
                }
            })
        );
    }

    #[test]
    fn serializes_personal_note_relocation_candidate_contract() {
        let dto = PersonalNoteRelocationCandidateDto {
            vault_relative_path: "Recovered/manual.md".to_owned(),
            occupied: false,
        };
        assert_eq!(
            serde_json::to_value(dto).expect("serialize relocation candidate"),
            json!({
                "vaultRelativePath": "Recovered/manual.md",
                "occupied": false
            })
        );
    }

    #[test]
    fn serializes_affected_scope_markdown_states() {
        let binding = PersonalNoteBinding {
            vault_relative_path: "Problems/last-known.md".to_owned(),
            content_digest: "digest".to_owned(),
            windows_file_key: None,
        };
        assert_eq!(
            serde_json::to_value(personal_note_read_state_dto(
                PersonalNoteReadState::LocationAnomaly {
                    binding: binding.clone(),
                }
            ))
            .expect("serialize location anomaly"),
            json!({ "state": "locationAnomaly", "lastKnownPath": "Problems/last-known.md" })
        );
        assert_eq!(
            serde_json::to_value(personal_note_read_state_dto(
                PersonalNoteReadState::VaultUnavailable { binding }
            ))
            .expect("serialize Vault unavailable"),
            json!({ "state": "vaultUnavailable", "lastKnownPath": "Problems/last-known.md" })
        );
    }

    #[test]
    fn serializes_startup_shell_contracts() {
        let setup = app_shell_status_dto(
            StartupDestination::Setup,
            Some(WorkspaceConfigurationStatus::Unconfigured),
        );
        assert_eq!(
            serde_json::to_value(setup).expect("serialize setup shell"),
            json!({
                "state": "setup",
                "recoveryReason": null,
                "supportedSchemaVersion": null,
                "foundSchemaVersion": null,
                "workspace": {
                    "state": "unconfigured",
                    "activeVaultPath": null,
                    "problemRootPath": null,
                    "knowledgeRootPath": null
                }
            })
        );

        let recovery = app_shell_status_dto(
            StartupDestination::Recovery {
                reason: StartupRecoveryReason::UnsupportedSchema {
                    found: 3,
                    supported: 2,
                },
            },
            None,
        );
        assert_eq!(
            serde_json::to_value(recovery).expect("serialize recovery shell"),
            json!({
                "state": "recovery",
                "recoveryReason": "unsupported_schema",
                "supportedSchemaVersion": 2,
                "foundSchemaVersion": 3,
                "workspace": null
            })
        );

        let (vault, problem_root, knowledge_root) = if cfg!(windows) {
            ("C:\\Vault", "C:\\Vault\\Problems", "C:\\Vault\\Knowledge")
        } else {
            ("/Vault", "/Vault/Problems", "/Vault/Knowledge")
        };
        let normal = app_shell_status_dto(
            StartupDestination::Normal,
            Some(WorkspaceConfigurationStatus::Configured(
                WorkspaceConfiguration::from_resolved(
                    vault.to_owned(),
                    problem_root.to_owned(),
                    knowledge_root.to_owned(),
                )
                .expect("normal workspace"),
            )),
        );
        assert_eq!(
            serde_json::to_value(normal).expect("serialize normal shell"),
            json!({
                "state": "normal",
                "recoveryReason": null,
                "supportedSchemaVersion": null,
                "foundSchemaVersion": null,
                "workspace": {
                    "state": "configured",
                    "activeVaultPath": vault,
                    "problemRootPath": problem_root,
                    "knowledgeRootPath": knowledge_root
                }
            })
        );
    }

    #[test]
    fn obsidian_uri_uses_a_canonical_file_inside_the_active_vault() {
        let vault = tempfile::tempdir().expect("temporary vault");
        let problems = vault.path().join("Problems");
        std::fs::create_dir(&problems).expect("problem directory");
        std::fs::write(problems.join("A note.md"), "# Problem\n").expect("personal note");

        let uri = obsidian_open_uri(
            vault.path().to_str().expect("utf-8 vault"),
            "Problems/A note.md",
        )
        .expect("safe Obsidian URI");

        assert!(uri.starts_with("obsidian://open?path="));
        assert!(uri.contains("A%20note.md"));
        assert!(!uri.contains("A+note.md"));
        let decoded_path = url::Url::parse(&uri)
            .expect("valid Obsidian URI")
            .query_pairs()
            .find_map(|(key, value)| (key == "path").then(|| value.into_owned()))
            .expect("path query parameter");
        assert!(!decoded_path.starts_with(r"\\?\"));
    }

    #[test]
    fn obsidian_uri_path_removes_windows_verbatim_prefixes() {
        assert_eq!(
            normalize_windows_verbatim_path(r"\\?\E:\ACM-Obsidian\题目笔记\CF-2256-C.md"),
            r"E:\ACM-Obsidian\题目笔记\CF-2256-C.md"
        );
        assert_eq!(
            normalize_windows_verbatim_path(r"\\?\UNC\server\share\Vault\Problems\A.md"),
            r"\\server\share\Vault\Problems\A.md"
        );
    }

    #[test]
    fn obsidian_uri_rejects_a_binding_outside_the_active_vault() {
        let parent = tempfile::tempdir().expect("temporary parent");
        let vault = parent.path().join("Vault");
        std::fs::create_dir(&vault).expect("vault");
        std::fs::write(parent.path().join("outside.md"), "# Outside\n").expect("outside note");

        assert_eq!(
            obsidian_open_uri(vault.to_str().expect("utf-8 vault"), "../outside.md"),
            Err("note_open_failed")
        );
    }

    #[test]
    fn graph_command_targets_the_native_global_graph_command() {
        let vault = tempfile::tempdir().expect("temporary vault");
        let name =
            obsidian_vault_name(vault.path().to_str().expect("utf-8 vault")).expect("vault name");
        assert!(!name.is_empty());
        let args = obsidian_graph_args(&name);
        assert_eq!(args[0], format!("vault={name}"));
        assert_eq!(args[1], "command");
        assert_eq!(args[2], "id=graph:open");
    }

    #[test]
    fn graph_vault_uri_encodes_special_vault_names() {
        let uri = obsidian_vault_uri("算法 Vault + 图谱").expect("valid URI");
        assert!(uri.contains("%E7%AE%97%E6%B3%95%20Vault%20%2B%20%E5%9B%BE%E8%B0%B1"));
    }

    #[test]
    fn graph_cli_rejects_disabled_cli_output_even_with_a_zero_exit_code() {
        assert!(obsidian_cli_response_is_success(true, "graph opened", ""));
        assert!(!obsidian_cli_response_is_success(
            true,
            "Command line interface is not enabled. Please turn it on in Settings.",
            ""
        ));
        assert!(!obsidian_cli_response_is_success(false, "", "graph failed"));
    }

    #[test]
    fn graph_cli_candidates_are_absolute_com_and_preserve_source_precedence() {
        let sandbox = tempfile::tempdir().expect("temporary executable directory");
        let path_directory = sandbox.path().join("path");
        let running_directory = sandbox.path().join("running");
        let install_root = sandbox.path().join("localappdata");
        std::fs::create_dir_all(&path_directory).expect("path directory");
        std::fs::create_dir_all(&running_directory).expect("running directory");
        std::fs::create_dir_all(install_root.join("Obsidian")).expect("install directory");
        let path_cli = path_directory.join("Obsidian.com");
        let running_cli = running_directory.join("Obsidian.com");
        let installed_cli = install_root.join("Obsidian/Obsidian.com");
        std::fs::write(&path_cli, []).expect("path cli");
        std::fs::write(&running_cli, []).expect("running cli");
        std::fs::write(&installed_cli, []).expect("installed cli");

        let candidates = obsidian_cli_candidates_from_sources(
            vec![path_directory],
            vec![running_directory.join("Obsidian.exe")],
            vec![install_root],
        );

        assert_eq!(candidates, vec![path_cli, running_cli, installed_cli]);
        assert!(candidates.iter().all(|candidate| candidate.is_absolute()));
        assert!(candidates.iter().all(|candidate| {
            candidate
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("obsidian.com"))
        }));
    }

    #[test]
    fn graph_cli_command_timeout_terminates_stalled_process() {
        let (program, args) = stalled_process_command();
        let started = std::time::Instant::now();
        let result = command_output_with_timeout(
            std::path::Path::new(&program),
            &args,
            std::time::Duration::from_millis(100),
        );

        assert_eq!(result, Err(CommandOutputError::TimedOut));
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    #[test]
    fn graph_cli_timeout_is_an_unconfirmed_submission_for_runtime_flow() {
        assert_eq!(
            map_obsidian_command_error(CommandOutputError::TimedOut),
            ObsidianGraphCommandError::SubmittedUnconfirmed
        );
        assert_eq!(
            map_obsidian_command_error(CommandOutputError::Failed),
            ObsidianGraphCommandError::Failed
        );
    }

    #[test]
    fn graph_open_results_keep_confirmed_and_unconfirmed_states_distinct() {
        assert_eq!(
            serde_json::to_value(ObsidianGraphOpenResult::ConfirmedSuccess).unwrap(),
            serde_json::json!("confirmedSuccess")
        );
        assert_eq!(
            serde_json::to_value(ObsidianGraphOpenResult::SubmittedUnconfirmed).unwrap(),
            serde_json::json!("submittedUnconfirmed")
        );
    }

    #[test]
    fn graph_cli_disabled_classifier_accepts_stdout_stderr_case_and_semantic_variants() {
        assert_eq!(
            classify_obsidian_cli_failure("Command line interface is not enabled", ""),
            Some(ObsidianGraphCommandError::CliDisabled)
        );
        assert_eq!(
            classify_obsidian_cli_failure("", "COMMAND LINE INTERFACE disabled in settings"),
            Some(ObsidianGraphCommandError::CliDisabled)
        );
        assert_eq!(
            classify_obsidian_cli_failure("CLI is not enabled", ""),
            Some(ObsidianGraphCommandError::CliDisabled)
        );
        assert_eq!(
            classify_obsidian_cli_failure("graph command failed", ""),
            None
        );
    }

    #[cfg(windows)]
    fn stalled_process_command() -> (String, Vec<String>) {
        (
            "ping.exe".to_owned(),
            vec!["127.0.0.1".to_owned(), "-n".to_owned(), "6".to_owned()],
        )
    }

    #[cfg(not(windows))]
    fn stalled_process_command() -> (String, Vec<String>) {
        ("sh".to_owned(), vec!["-c".to_owned(), "sleep 5".to_owned()])
    }

    #[test]
    fn knowledge_open_errors_remain_specific_and_non_mutating() {
        assert_eq!(
            knowledge_index_error_code(
                acm_os_application::KnowledgeIndexError::KnowledgeNodeNotFound
            ),
            "knowledge_node_not_found"
        );
        assert_eq!(
            knowledge_index_error_code(
                acm_os_application::KnowledgeIndexError::KnowledgeRootUnavailable
            ),
            "knowledge_root_unavailable"
        );
    }

    #[test]
    fn knowledge_understanding_ipc_accepts_only_frozen_levels_and_serializes_history() {
        assert_eq!(
            knowledge_understanding_level("deep"),
            Ok(acm_os_domain::KnowledgeUnderstandingLevel::Deep)
        );
        assert_eq!(
            knowledge_understanding_level("mastered"),
            Err("invalid_understanding_level")
        );
        let dto =
            knowledge_understanding_dto(acm_os_application::KnowledgeUnderstandingProjection {
                knowledge_node_id: "node-1".to_owned(),
                current: acm_os_domain::KnowledgeUnderstandingLevel::Basic,
                historical_highest: acm_os_domain::KnowledgeUnderstandingLevel::Deep,
                first_reached_highest_on: acm_os_domain::LocalDate::parse_iso("2026-08-13")
                    .expect("valid date"),
            });
        assert_eq!(
            serde_json::to_value(dto).expect("serialize understanding"),
            json!({
                "knowledgeNodeId": "node-1",
                "current": "basic",
                "historicalHighest": "deep",
                "firstReachedHighestOn": "2026-08-13"
            })
        );
    }
}
