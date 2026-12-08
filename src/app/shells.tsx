import { ProblemLibrary } from "./ProblemLibrary";
import { ContestParticipationPanel } from "./ContestParticipationPanel";
import { PersonalNotePanel } from "./PersonalNotePanel";
import { NotePromptPanel } from "./NotePromptPanel";
import { SingleProblemImport } from "./SingleProblemImport";
import { getIndependentProblems, type IndependentProblemDto } from "../ipc/single-problem";
import { Books, CalendarDots, ChartBar, Flower, Gear, House, Notebook, Graph, Trophy } from "@phosphor-icons/react";
import { TodayOverview } from "./TodayOverview";
import sakuraStudy from "../assets/sakura-study.png";
import { LearningCalendar } from "./LearningCalendar";
import { ProblemLibrarySelection } from "./ProblemLibrarySelection";
import { ProblemActions } from "./ProblemActions";
import { ExternalSourceLink } from "./ExternalSourceLink";
import { displayPath } from "./display-path";
import { VaultManagerPanel } from "./VaultManagerPanel";
import { OjAccountsSettings } from "./OjPracticePanels";
import { TrainingOverview } from "./TrainingOverview";
import { KnowledgeIndexList } from "./KnowledgeIndexList";
import {
  type FormEvent,
  type MouseEvent,
  type RefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import katex from "katex";
import "katex/dist/katex.min.css";
import contestBookShell from "../assets/contest-book-shell.png";
import contestDisplayStandBack from "../assets/contest-display-stand-back.png";
import contestDisplayStandFront from "../assets/contest-display-stand-front.png";
import contestCabinetLeft from "../assets/contest-cabinet-left.png";
import contestCabinetCenter from "../assets/contest-cabinet-center.png";
import contestCabinetRight from "../assets/contest-cabinet-right.png";
import contestCabinetShelfForeground1 from "../assets/contest-cabinet-shelf-foreground-1.png";
import contestCabinetShelfForeground2 from "../assets/contest-cabinet-shelf-foreground-2.png";
import contestCabinetShelfForeground3 from "../assets/contest-cabinet-shelf-foreground-3.png";
import type { FoundationStatus } from "../ipc/foundation";
import {
  confirmKnowledgeUnderstanding,
  confirmKnowledgeMarkdownDeleted,
  acceptExistingKnowledgeCandidate,
  acceptExistingKnowledgeCandidateById,
  loadKnowledgeDetail,
  loadKnowledgeIndex,
  loadKnowledgeRelocationCandidates,
  loadKnowledgeCandidates,
  loadKnowledgeCandidatesById,
  loadKnowledgeReevaluationSuggestion,
  openObsidianGraph,
  type ObsidianGraphOpenResult,
  openKnowledgeInObsidian,
  rebindKnowledgeNode,
  resolveKnowledgeIdentityConflict,
  setKnowledgeCandidateDisposition,
  setKnowledgeCandidateDispositionById,
  type KnowledgeCandidateDto,
  type CanonicalKnowledgeCandidateDto,
  type KnowledgeDetailDto,
  type KnowledgeNodeDto,
  type KnowledgeRelocationCandidateDto,
  type KnowledgeIdentityConflictDto,
  type KnowledgeUnderstandingLevel,
} from "../ipc/knowledge";
import {
  createPersonalNote,
  createPersonalNoteById,
  completeReview,
  confirmPersonalNoteDeleted,
  confirmPersonalNoteDeletedById,
  deletePersonalNote,
  deletePersonalNoteById,
  getContestDetail,
  getContestShelf,
  listContestLibraryFamilies,
  createContestLibraryFamily,
  renameContestLibraryFamily,
  deleteContestLibraryFamily,
  listContestLibrarySeries,
  createContestLibrarySeries,
  renameContestLibrarySeries,
  deleteContestLibrarySeries,
  listContestLibraryYears,
  listContestLibraryYearEntities,
  createContestLibraryYear,
  renameContestLibraryYear,
  deleteContestLibraryYear,
  listContestLibraryPlacements,
  createContestLibraryPlacement,
  updateContestLibraryPlacement,
  removeContestLibraryPlacement,
  listContestLibraryContests,
  getCanonicalProblemDetail,
  getCanonicalStatementAssets,
  getLightweightProblemDetail,
  getLightweightProblems,
  getPersonalNoteProjection,
  getPersonalNoteProjectionById,
  getPersonalNoteRelocationCandidates,
  getPersonalNoteRelocationCandidatesById,
  getReviewFocus,
  getReviewHelpDrawer,
  getReviewAttemptHistory,
  getReviewHistory,
  getReviewHistoryById,
  getStatementAssets,
  importCodeforcesContest,
  importManualCodeforcesContest,
  completeContestFacts,
  correctContestProblemFacts,
  previewContestAiAnalysis,
  saveContestAiAnalysis,
  setContestArchived,
  previewDeleteContest,
  deleteContest,
  openPersonalNoteInObsidian,
  openPersonalNoteInObsidianById,
  openOriginalOj,
  rebindPersonalNote,
  rebindPersonalNoteById,
  revealReviewHelp,
  startOrResumeReview,
  startOrResumeReviewById,
  transitionProblemLifecycle,
  transitionProblemLifecycleById,
  updateProblemMasteryEvidence,
  updateProblemMasteryEvidenceById,
  voidReview,
  type CompleteReviewInputDto,
  type CompletedReviewAttemptDto,
  type ContestDetailDto,
  type ContestAiAnalysisPreviewDto,
  type ContestDeletePreviewDto,
  type ContestFinalResultDto,
  type ContestUpsolveDecisionDto,
  type ContestShelfItemDto,
  type ContestLibraryFamilyDto,
  type ContestLibrarySeriesDto,
  type ContestLibraryYearDto,
  type ContestLibraryPlacementDto,
  type ContestLibrarySeriesFilterDto,
  type ContestLibraryYearFilterDto,
  type ContestLibraryScopeDto,
  type ContestLibraryArchiveFilterDto,
  type CanonicalProblemDetailDto,
  type LightweightProblemDetailDto,
  type LightweightProblemItemDto,
  type PersonalNoteReadStateDto,
  type PersonalNoteRelocationCandidateDto,
  type ProblemLifecycleActionDto,
  type ProblemMasteryEvidenceDto,
  type ReviewFocusDto,
  type RevealedReviewHelpDto,
  type ReviewHelpDrawerDto,
  type ReviewHelpItemDto,
  type ReviewHelpLevel,
  type ReviewHistoryDto,
  type ReviewHistoryItemDto,
  type CanonicalReviewHistoryDto,
  type CanonicalReviewHistoryItemDto,
  type ReviewFailureReasonCodeDto,
  type SubmissionResultDto,
} from "../ipc/contest";
import { onPersonalNoteInvalidated } from "../ipc/personal-note-events";
import {
  acceptTodayExtraSuggestion,
  applyTodayReplan,
  completeTodayEntry,
  loadToday,
  loadTodayExtraSuggestions,
  loadWeeklyAcmBudget,
  previewTodayReplan,
  reorderToday,
  saveWeeklyAcmBudget,
  type TodayEntryDto,
  type TodayExtraSuggestionsPreviewDto,
  type TodayReplanPreviewDto,
  type TodaySnapshotDto,
  type WeeklyAcmBudgetDto,
} from "../ipc/today";
import {
  createDiagnosticExport,
  previewDiagnosticExport,
  type DiagnosticExportPreviewDto,
} from "../ipc/startup";
import {
  activateReward,
  archiveCustomReward,
  createCustomReward,
  createRewardIntentId,
  getRewardAccountSummary,
  getRewardActivationState,
  getRewardRedemptionHistory,
  listCustomRewards,
  redeemCustomReward,
  refundCustomReward,
  updateCustomReward,
  type CustomRewardDto,
  type RedemptionHistoryItemDto,
  type RedemptionResultDto,
  type RewardAccountSummaryDto,
} from "../ipc/reward";
import type { StartupRecoveryReasonCode } from "../ipc/startup";
import {
  configureWorkspace,
  describeWorkspaceError,
  parseWorkspaceConfigurationError,
  type WorkspaceConfigurationDraft,
  type WorkspaceConfigurationErrorDto,
  type WorkspacePathField,
  type WorkspaceStatusDto,
} from "../ipc/workspace";
import {
  createManualBackup,
  loadBackupInventory,
  previewManualBackup,
  type BackupInventoryDto,
  type ManualBackupPreviewDto,
} from "../ipc/workspace";
import type { AppRoute, NormalPage } from "./routing";
import { displayProblemTitle } from "./translation";
import { t } from "./i18n";
import { getErrorPresentation } from "./i18n/errors";
import { LoadingState } from "./ui/states";

type Navigate = (pathname: string, options?: { replace?: boolean }) => void;
type ConfiguredWorkspace = Extract<WorkspaceStatusDto, { state: "configured" }>;

const EMPTY_WORKSPACE_DRAFT: WorkspaceConfigurationDraft = {
  activeVaultPath: "",
  problemRootPath: "",
  knowledgeRootPath: "",
};

export function LoadingShell() {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  return (
    <main aria-busy="true" className="gate-shell gate-shell--loading">
      <Brand />
      <p className="eyebrow">启动检查</p>
      <h1 ref={headingRef} tabIndex={-1}>正在检查系统事实</h1>
      <LoadingState message={t("shell.checkingFacts")} />
    </main>
  );
}

export function RecoveryShell({
  reason,
  supportedSchemaVersion,
  foundSchemaVersion,
}: {
  reason: StartupRecoveryReasonCode | "startup_status_unavailable";
  supportedSchemaVersion: number | null;
  foundSchemaVersion: number | null;
}) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [diagnosticPreview, setDiagnosticPreview] = useState<DiagnosticExportPreviewDto | null>(null);
  const [diagnosticResult, setDiagnosticResult] = useState<string | null>(null);
  const [diagnosticError, setDiagnosticError] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const inspectDiagnostics = () => {
    setDiagnosticError(null);
    previewDiagnosticExport().then(setDiagnosticPreview).catch(() => setDiagnosticError(t("recovery.previewError")));
  };
  const exportDiagnostics = () => {
    setExporting(true);
    setDiagnosticError(null);
    createDiagnosticExport().then((result) => setDiagnosticResult(result.path)).catch(() => setDiagnosticError(t("recovery.exportError"))).finally(() => setExporting(false));
  };
  return (
    <main className="gate-shell gate-shell--recovery">
      <Brand />
      <p className="eyebrow">恢复模式</p>
      <h1 ref={headingRef} tabIndex={-1}>{t("shell.normalBlocked")}</h1>
      <p>{t("recovery.summary")}</p>
      <section aria-labelledby="recovery-detail" className="gate-panel" role="alert">
        <h2 id="recovery-detail">诊断状态</h2>
        <dl className="detail-list">
          <dt>原因</dt>
          <dd>{reason}</dd>
          {supportedSchemaVersion !== null ? (
            <>
              <dt>支持的数据库结构版本</dt>
              <dd>{supportedSchemaVersion}</dd>
            </>
          ) : null}
          {foundSchemaVersion !== null ? (
            <>
              <dt>检测到的数据库结构版本</dt>
              <dd>{foundSchemaVersion}</dd>
            </>
          ) : null}
        </dl>
      </section>
      <p className="safe-note">{t("recovery.noAutomaticRepair")}</p>
      <section aria-labelledby="recovery-tools" className="gate-panel">
        <h2 id="recovery-tools">恢复诊断</h2>
        <p>生成经过隐私过滤的 JSON 诊断包，供人工检查或技术支持使用。</p>
        <div className="action-row">
          <button className="secondary-action" onClick={inspectDiagnostics} type="button">预览导出</button>
          <button className="primary-action" disabled={exporting} onClick={exportDiagnostics} type="button">{exporting ? t("recovery.exporting") : t("recovery.createExport")}</button>
        </div>
        {diagnosticPreview ? <p className="system-caption">{t("recovery.previewSummary", { directory: diagnosticPreview.outputDirectory, count: diagnosticPreview.sections.length })}</p> : null}
        {diagnosticResult ? <p aria-live="polite" className="safe-note">{t("recovery.created", { path: diagnosticResult })}</p> : null}
        {diagnosticError ? <p role="alert" className="error-message">{diagnosticError}</p> : null}
      </section>
    </main>
  );
}

export function SetupShell({
  foundation,
  onConfigured,
}: {
  foundation: FoundationStatus;
  onConfigured: (workspace: ConfiguredWorkspace) => void;
}) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [draft, setDraft] = useState(EMPTY_WORKSPACE_DRAFT);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [issue, setIssue] = useState<WorkspaceConfigurationErrorDto | null>(null);
  const savingRef = useRef(false);
  const activeVaultRef = useRef<HTMLInputElement>(null);
  const problemRootRef = useRef<HTMLInputElement>(null);
  const knowledgeRootRef = useRef<HTMLInputElement>(null);

  const updateDraft = (field: keyof WorkspaceConfigurationDraft, value: string) => {
    setDraft((current) => ({ ...current, [field]: value }));
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (savingRef.current) return;
    savingRef.current = true;
    setSaving(true);
    setError(null);
    setIssue(null);
    try {
      const workspace = await configureWorkspace(draft);
      if (workspace.state !== "configured") {
        throw new Error("Workspace configuration returned an invalid state");
      }
      onConfigured(workspace);
    } catch (cause: unknown) {
      const nextIssue = parseWorkspaceConfigurationError(cause);
      setIssue(nextIssue);
      setError(describeWorkspaceError(cause));
      focusField(nextIssue?.field ?? null, {
        active_vault: activeVaultRef,
        problem_root: problemRootRef,
        knowledge_root: knowledgeRootRef,
      });
    } finally {
      savingRef.current = false;
      setSaving(false);
    }
  };

  const fieldHasError = (field: WorkspacePathField) => issue?.field === field;

  return (
    <main className="gate-shell gate-shell--setup">
      <Brand />
      <p className="eyebrow">{t("setup.eyebrow")}</p>
      <h1 ref={headingRef} tabIndex={-1}>{t("setup.title")}</h1>
      <p>{t("setup.description")}</p>
      <form className="workspace-form gate-panel" onSubmit={submit}>
        <WorkspaceField
          describedBy="active-vault-error"
          error={fieldHasError("active_vault") ? error : null}
          inputRef={activeVaultRef}
          label={t("setup.activeVault")}
          onChange={(value) => updateDraft("activeVaultPath", value)}
          value={draft.activeVaultPath}
        />
        <WorkspaceField
          describedBy="problem-root-error"
          error={fieldHasError("problem_root") ? error : null}
          inputRef={problemRootRef}
          label={t("setup.problemRoot")}
          onChange={(value) => updateDraft("problemRootPath", value)}
          value={draft.problemRootPath}
        />
        <WorkspaceField
          describedBy="knowledge-root-error"
          error={fieldHasError("knowledge_root") ? error : null}
          inputRef={knowledgeRootRef}
          label={t("setup.knowledgeRoot")}
          onChange={(value) => updateDraft("knowledgeRootPath", value)}
          value={draft.knowledgeRootPath}
        />
        <button className="primary-action" disabled={saving} type="submit">
          {saving ? t("shell.validatingWorkspace") : t("shell.saveEnter")}
        </button>
        {error && (!issue || issue.field === null) ? (
          <p aria-live="assertive" className="error-message">
            {error}
          </p>
        ) : null}
      </form>
      <p className="system-caption">
        {t("setup.coreBoundary", { status: foundationCaption(foundation) })}
      </p>
    </main>
  );
}

export function NormalAppShell({
  route,
  workspace,
  foundation,
  navigate,
}: {
  route: Exclude<AppRoute, { kind: "review" }>;
  workspace: ConfiguredWorkspace;
  foundation: FoundationStatus;
  navigate: Navigate;
}) {
  return (
    <div className="normal-shell">
      <aside className="app-sidebar">
        <Brand />
      <a className="skip-link" href="#main-content">{t("shell.skipContent")}</a>
        <nav aria-label={t("shell.primaryNav")}>
          <ShellLink active={route.kind === "normal" && route.page === "home"} href="/home" navigate={navigate}><ChartBar size={19} weight="regular" aria-hidden="true" />{t("nav.home")}</ShellLink>
          <ShellLink active={route.kind === "normal" && route.page === "today"} href="/today" navigate={navigate}><House size={19} weight="regular" aria-hidden="true" />{t("nav.today")}</ShellLink>
          <ShellLink active={route.kind === "normal" && route.page === "calendar"} href="/calendar" navigate={navigate}><CalendarDots size={19} weight="regular" aria-hidden="true" />{t("nav.calendar")}</ShellLink>
          <ShellLink active={route.kind === "normal" && route.page === "contests"} href="/contests" navigate={navigate}><Books size={19} weight="regular" aria-hidden="true" />{t("nav.contests")}</ShellLink>
          <ShellLink active={route.kind === "normal" && route.page === "problems"} href="/problems" navigate={navigate}><Notebook size={19} weight="regular" aria-hidden="true" />{t("nav.problems")}</ShellLink>
          <ShellLink active={route.kind === "normal" && route.page === "knowledge"} href="/knowledge" navigate={navigate}><Graph size={19} weight="regular" aria-hidden="true" />{t("nav.knowledge")}</ShellLink>
          <ShellLink active={route.kind === "normal" && route.page === "reward"} href="/reward" navigate={navigate}><Trophy size={19} weight="regular" aria-hidden="true" />{t("nav.reward")}</ShellLink>
        </nav>
        <div className="sidebar-study"><img alt="" aria-hidden="true" src={sakuraStudy} /><p>每天学一点，把题真正学会。</p></div>
        <nav aria-label={t("shell.toolsNav")} className="tool-nav">
          <ShellLink active={route.kind === "normal" && route.page === "settings"} href="/settings" navigate={navigate}><Gear size={19} weight="regular" aria-hidden="true" />{t("nav.settings")}</ShellLink>
        </nav>
        <p className="system-caption">
          {t("shell.systemFacts")} {foundationCaption(foundation)}
        </p>
      </aside>
      <main className="normal-content" id="main-content" tabIndex={-1}>
        {route.kind === "normal" ? (
          <NormalPageContent navigate={navigate} page={route.page} workspace={workspace} />
        ) : route.kind === "contestDetail" ? (
          <ContestDetail contestId={route.contestId} navigate={navigate} />
        ) : route.kind === "problemDetail" ? (
          <ProblemDetail contestId={route.contestId} index={route.index} navigate={navigate} />
        ) : route.kind === "canonicalProblemDetail" ? (
          <ProblemDetail problemId={route.problemId} navigate={navigate} />
        ) : (
          <NotFoundContent pathname={route.pathname} navigate={navigate} />
        )}
      </main>
    </div>
  );
}

export function ReviewFocusShell({ attemptId, navigate }: { attemptId: string; navigate: Navigate }) {
  const mainRef = useRouteFocus<HTMLDivElement>();
  const [focus, setFocus] = useState<ReviewFocusDto | null>(null);
  const [renderedHtml, setRenderedHtml] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const [helpOpen, setHelpOpen] = useState(false);
  const [helpDrawer, setHelpDrawer] = useState<ReviewHelpDrawerDto | null>(null);
  const [helpError, setHelpError] = useState<string | null>(null);
  const [pendingHelp, setPendingHelp] = useState<ReviewHelpItemDto | null>(null);
  const [revealedHelp, setRevealedHelp] = useState<RevealedReviewHelpDto[]>([]);
  const [revealingLevel, setRevealingLevel] = useState<ReviewHelpLevel | null>(null);
  const [completedReview, setCompletedReview] = useState<CompletedReviewAttemptDto | null>(null);
  const [terminalHistory, setTerminalHistory] = useState<CanonicalReviewHistoryItemDto | null>(null);
  const [completion, setCompletion] = useState<CompleteReviewInputDto>(() => emptyReviewCompletion(attemptId));
  const [completionError, setCompletionError] = useState<string | null>(null);
  const [ojOpenError, setOjOpenError] = useState<string | null>(null);
  const [completing, setCompleting] = useState(false);
  const [voidOpen, setVoidOpen] = useState(false);
  const [voidReason, setVoidReason] = useState("");
  const helpHeadingRef = useRef<HTMLHeadingElement>(null);
  const helpButtonRef = useRef<HTMLButtonElement>(null);
  const helpDrawerRef = useRef<HTMLElement>(null);
  const helpConfirmRef = useRef<HTMLDivElement>(null);
  const helpConfirmButtonRef = useRef<HTMLButtonElement>(null);
  const voidButtonRef = useRef<HTMLButtonElement>(null);
  const voidDialogRef = useRef<HTMLDivElement>(null);
  const voidReasonRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    let active = true;
    const objectUrls: string[] = [];
    getReviewFocus(attemptId).then((nextFocus) => {
      if (!active) return;
      const assetUrls = new Map<string, string>();
      for (const asset of nextFocus.statementAssets) {
        const objectUrl = URL.createObjectURL(
          new Blob([new Uint8Array(asset.bytes)], { type: asset.mediaType }),
        );
        objectUrls.push(objectUrl);
        assetUrls.set(asset.localRef, objectUrl);
      }
      setFocus(nextFocus);
      setRenderedHtml(sanitizeStatementForRender(nextFocus.statementSanitizedHtml, assetUrls));
    }).catch(() => {
      if (!active) return;
      getReviewAttemptHistory(attemptId)
        .then((history) => { if (active && history.status !== "inProgress") setTerminalHistory(history); })
        .catch(() => { if (active) setFailed(true); });
    });
    return () => {
      active = false;
      for (const objectUrl of objectUrls) URL.revokeObjectURL(objectUrl);
    };
  }, [attemptId]);

  useEffect(() => {
    if (helpOpen) helpHeadingRef.current?.focus();
  }, [helpOpen, helpDrawer]);

  useEffect(() => {
    const container = voidOpen
      ? voidDialogRef.current
      : pendingHelp
        ? helpConfirmRef.current
        : helpOpen
          ? helpDrawerRef.current
          : null;
    if (!container) return;
    const initial = voidOpen
      ? voidReasonRef.current
      : pendingHelp
        ? helpConfirmButtonRef.current
        : helpHeadingRef.current;
    initial?.focus();
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        if (voidOpen) {
          setVoidOpen(false);
          queueMicrotask(() => voidButtonRef.current?.focus());
        } else if (pendingHelp) {
          setPendingHelp(null);
          queueMicrotask(() => helpHeadingRef.current?.focus());
        } else {
          closeHelpDrawer();
        }
        return;
      }
      if (event.key !== "Tab") return;
      const focusable = [...container.querySelectorAll<HTMLElement>(
        'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])',
      )];
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, [helpOpen, pendingHelp, voidOpen]);

  function openHelpDrawer() {
    setHelpOpen(true);
    setHelpDrawer(null);
    setHelpError(null);
    getReviewHelpDrawer(attemptId)
      .then(setHelpDrawer)
      .catch(() => setHelpError(t("review.helpLoadError")));
  }

  function openOriginalOjFromReview(event: MouseEvent<HTMLAnchorElement>) {
    event.preventDefault();
    if (!focus) return;
    setOjOpenError(null);
    openOriginalOj(focus.sourceUrl).catch((error: unknown) => {
      setOjOpenError(String(error).includes("unsafe_external_url")
        ? t("review.ojUnsafe")
        : t("review.ojOpenError"));
    });
  }

  function closeHelpDrawer() {
    setHelpOpen(false);
    setPendingHelp(null);
    queueMicrotask(() => helpButtonRef.current?.focus());
  }

  function performReveal(item: ReviewHelpItemDto, impactAcknowledged: boolean) {
    setRevealingLevel(item.level);
    setHelpError(null);
    revealReviewHelp(attemptId, item.level, impactAcknowledged)
      .then((revealed) => {
        setRevealedHelp((current) => [
          ...current.filter((entry) => entry.level !== revealed.level),
          revealed,
        ]);
        setHelpDrawer((current) => current && ({
          ...current,
          items: current.items.map((entry) => entry.level === revealed.level
            ? { ...entry, revealedAtUtc: revealed.revealedAtUtc }
            : entry),
        }));
        setPendingHelp(null);
      })
      .catch((error: unknown) => {
        setHelpError(String(error).includes("review_help_confirmation_required")
          ? t("review.revealConfirmError")
          : t("review.revealError"));
      })
      .finally(() => setRevealingLevel(null));
  }

  function requestReveal(item: ReviewHelpItemDto) {
    if (item.revealedAtUtc) performReveal(item, false);
    else setPendingHelp(item);
  }

  function submitCompletion(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setCompleting(true);
    setCompletionError(null);
    completeReview(completion)
      .then((result) => {
        setCompletedReview(result);
        setHelpOpen(false);
      })
      .catch((error: unknown) => {
        const code = String(error);
        setCompletionError(code.includes("review_failure_reason_required")
          ? t("review.failureReasonRequired")
          : code.includes("review_completion_facts_invalid")
            ? t("review.invalidFacts")
            : t("review.completeError"));
      })
      .finally(() => setCompleting(false));
  }

  function confirmVoid() {
    setCompletionError(null);
    voidReview(attemptId, voidReason)
      .then((history) => {
        setTerminalHistory(history);
        setVoidOpen(false);
      })
      .catch(() => setCompletionError(t("review.voidError")));
  }
  return (
    <main className="review-shell" ref={mainRef} tabIndex={-1}>
      <header className="review-header">
        <div>
          <p className="eyebrow">M4 · 复习专注</p>
          <h1>{focus ? displayProblemTitle("", focus.title) : t("review.focusWorkspace")}</h1>
        </div>
        <button className="secondary-action" onClick={() => navigate("/today")} type="button">
          返回今日计划
        </button>
      </header>
      {completedReview ? (
        <ReviewEvidenceCard completed={completedReview} />
      ) : terminalHistory ? (
        <ReviewHistoryEvidenceCard item={terminalHistory} />
      ) : failed ? (
        <section className="review-stage" role="alert">
          <h2>复习记录不可用</h2>
          <p>复习结果和学习状态均未改变。</p>
        </section>
      ) : !focus || renderedHtml === null ? (
        <section aria-busy="true" className="review-stage"><p>{t("review.loadingStatement")}</p></section>
      ) : (
        <>
          <section aria-labelledby="review-attempt-metadata" className="review-stage">
            <h2 id="review-attempt-metadata">首次冷启动复习</h2>
            <p>
              {reviewAttemptTypeLabel(focus.attempt.attemptType)} · 计划日期 {focus.attempt.scheduledDueLocalDate}
              {focus.attempt.startedEarly ? " · 已提前开始" : ""}
            </p>
            {/^https?:\/\//.test(focus.sourceUrl) ? <a href={focus.sourceUrl} onClick={openOriginalOjFromReview} rel="noreferrer" target="_blank">{t("review.openOj")}</a> : null}
            {ojOpenError ? <p role="alert">{ojOpenError}</p> : null}
            <button className="secondary-action" onClick={openHelpDrawer} ref={helpButtonRef} type="button">{t("review.openHelp")}</button>
            <p className="safe-note">旧笔记、提示、题解、比赛历史和复习历史不会加载到此专注视图。</p>
          </section>
          <section className="review-stage statement-view" aria-labelledby="review-statement-heading">
            <div className="statement-heading-row"><h2 id="review-statement-heading">题面快照</h2></div>
            <div dangerouslySetInnerHTML={{ __html: renderedHtml }} />
          </section>
          <form className="review-stage review-facts-form" onSubmit={submitCompletion}>
            <div>
              <p className="eyebrow">依据事实，而不是自选评分</p>
              <h2>完成本次复习</h2>
              <p>系统根据这些事实和已记录的帮助使用情况推导掌握、部分掌握或未通过。</p>
            </div>
            <fieldset>
              <legend>提交事实</legend>
              <label><input checked={completion.finalAc} onChange={(event) => setCompletion({ ...completion, finalAc: event.target.checked })} type="checkbox" /> 最终结果为 AC</label>
              <label>{t("review.firstSubmissionResult")}<select value={completion.firstSubmissionResult} onChange={(event) => { const result = event.target.value as SubmissionResultDto; setCompletion({ ...completion, firstSubmissionResult: result, firstSubmissionOther: result === "other" ? completion.firstSubmissionOther : null }); }}>{submissionResultOptions()}</select></label>
              {completion.firstSubmissionResult === "other" ? <label>{t("review.firstResultDetail")}<input maxLength={120} onChange={(event) => setCompletion({ ...completion, firstSubmissionOther: event.target.value })} required value={completion.firstSubmissionOther ?? ""} /></label> : null}
              <label>{t("review.finalResult")}<select value={completion.finalResult} onChange={(event) => { const result = event.target.value as SubmissionResultDto; setCompletion({ ...completion, finalResult: result, finalResultOther: result === "other" ? completion.finalResultOther : null }); }}>{submissionResultOptions()}</select></label>
              {completion.finalResult === "other" ? <label>{t("review.finalResultDetail")}<input maxLength={120} onChange={(event) => setCompletion({ ...completion, finalResultOther: event.target.value })} required value={completion.finalResultOther ?? ""} /></label> : null}
              <label>{t("review.totalSubmissions")}<input min="1" onChange={(event) => setCompletion({ ...completion, totalSubmissions: Number(event.target.value) })} required type="number" value={completion.totalSubmissions} /></label>
            </fieldset>
            <fieldset>
              <legend>独立性</legend>
              <label><input checked={completion.ideaIndependent} onChange={(event) => setCompletion({ ...completion, ideaIndependent: event.target.checked })} type="checkbox" /> {t("review.ideaIndependent")}</label>
              <label><input checked={completion.implementationIndependent} onChange={(event) => setCompletion({ ...completion, implementationIndependent: event.target.checked })} type="checkbox" /> {t("review.implementationIndependent")}</label>
              <label>{t("review.debug")}<select value={completion.debugIndependence} onChange={(event) => setCompletion({ ...completion, debugIndependence: event.target.value as CompleteReviewInputDto["debugIndependence"] })}><option value="notNeeded">{t("review.debugNone")}</option><option value="independent">{t("review.debugIndependent")}</option><option value="usedSolvingHelp">{t("review.debugHelp")}</option></select></label>
              <label>{t("review.externalHelp")}<select value={completion.externalHelp} onChange={(event) => setCompletion({ ...completion, externalHelp: event.target.value as CompleteReviewInputDto["externalHelp"] })}><option value="none">{t("review.helpNone")}</option><option value="solvingHint">{t("review.helpHint")}</option><option value="fullSolution">{t("review.helpFull")}</option></select></label>
            </fieldset>
            <fieldset>
              <legend>失败原因</legend>
              <p>{t("review.failureReasonHelp")}</p>
              {reviewFailureReasonOptions.map(([code, label]) => <label key={code}><input checked={completion.failureReasons.some((reason) => reason.code === code)} onChange={(event) => setCompletion({ ...completion, failureReasons: event.target.checked ? [...completion.failureReasons, { code, otherText: null }] : completion.failureReasons.filter((reason) => reason.code !== code) })} type="checkbox" /> {label}</label>)}
              {completion.failureReasons.some((reason) => reason.code === "other") ? <label>{t("review.otherReason")}<input maxLength={500} onChange={(event) => setCompletion({ ...completion, failureReasons: completion.failureReasons.map((reason) => reason.code === "other" ? { ...reason, otherText: event.target.value } : reason) })} required value={completion.failureReasons.find((reason) => reason.code === "other")?.otherText ?? ""} /></label> : null}
            </fieldset>
            {completionError ? <p role="alert">{completionError}</p> : null}
            <div className="button-row"><button disabled={completing} type="submit">{completing ? t("review.completing") : t("review.completeFromFacts")}</button><button className="secondary-action" onClick={() => setVoidOpen(true)} ref={voidButtonRef} type="button">{t("review.voidMistaken")}</button></div>
          </form>
          {[...revealedHelp]
            .sort((left, right) => left.level - right.level)
            .map((revealed) => (
              <section className="review-stage review-help-content" key={revealed.level} aria-labelledby={`revealed-help-${revealed.level}`}>
                <h2 id={`revealed-help-${revealed.level}`}>{t("review.level", { level: revealed.level })} · {revealed.title}</h2>
                <p>{t("review.usageRecorded")} {revealed.revealedAtUtc}。</p>
                <pre>{revealed.contentMarkdown}</pre>
              </section>
            ))}
        </>
      )}
      {helpOpen ? (
        <aside aria-describedby="review-help-description" aria-labelledby="review-help-title" aria-modal="true" className="review-help-drawer" ref={helpDrawerRef} role="dialog">
          <div className="review-help-drawer__header">
            <div>
              <p className="eyebrow">查看前的影响说明</p>
              <h2 id="review-help-title" ref={helpHeadingRef} tabIndex={-1}>{t("review.helpTitle")}</h2>
            </div>
            <button className="secondary-action" onClick={closeHelpDrawer} type="button">{t("review.close")}</button>
          </div>
          <p id="review-help-description">{t("review.helpDescription")}</p>
          {helpError ? <p role="alert">{helpError}</p> : null}
          {!helpDrawer && !helpError ? <p aria-busy="true">{t("review.checkingMarkdown")}</p> : null}
          <ol className="review-help-levels">
            {helpDrawer?.items.map((item) => (
              <li key={item.level}>
                <div><strong>{t("review.level", { level: item.level })} · {reviewHelpLevelLabel(item.level)}</strong><span>{reviewHelpConsequence(item.consequence)}</span></div>
                <button
                  disabled={!item.available || revealingLevel !== null}
                  onClick={() => requestReveal(item)}
                  type="button"
                >
                  {revealingLevel === item.level ? t("review.recording") : item.revealedAtUtc ? t("review.openAgain") : item.available ? t("review.reveal") : t("review.unavailable")}
                </button>
              </li>
            ))}
          </ol>
          {pendingHelp ? (
            <div aria-describedby="review-help-confirm-description" aria-labelledby="review-help-confirm-title" aria-modal="true" className="review-help-confirm" ref={helpConfirmRef} role="alertdialog">
              <h3 id="review-help-confirm-title">{t("review.revealLevel", { level: pendingHelp.level })}</h3>
              <p id="review-help-confirm-description">
                {pendingHelp.level === 5
                  ? t("review.fullSolutionConsequence")
                  : t("review.helpConsequence")}
              </p>
              <div className="button-row">
                <button onClick={() => performReveal(pendingHelp, true)} ref={helpConfirmButtonRef} type="button">{t("review.confirmReveal")}</button>
                <button className="secondary-action" onClick={() => { setPendingHelp(null); queueMicrotask(() => helpHeadingRef.current?.focus()); }} type="button">{t("common.cancel")}</button>
              </div>
            </div>
          ) : null}
        </aside>
      ) : null}
      {voidOpen ? (
        <div className="modal-backdrop"><div aria-describedby="void-review-description" aria-labelledby="void-review-title" aria-modal="true" ref={voidDialogRef} role="alertdialog"><h2 id="void-review-title">{t("review.voidTitle")}</h2><p id="void-review-description">{t("review.voidDescription")}</p><label>{t("review.reason")}<input onChange={(event) => setVoidReason(event.target.value)} ref={voidReasonRef} value={voidReason} /></label><div className="button-row"><button disabled={!voidReason.trim()} onClick={confirmVoid} type="button">{t("review.voidMistaken")}</button><button className="secondary-action" onClick={() => { setVoidOpen(false); queueMicrotask(() => voidButtonRef.current?.focus()); }} type="button">{t("common.cancel")}</button></div></div></div>
      ) : null}
    </main>
  );
}

function NormalPageContent({ page, workspace, navigate }: { page: NormalPage; workspace: ConfiguredWorkspace; navigate: Navigate }) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  if (page === "home") return <TrainingOverview headingRef={headingRef} navigate={navigate} />;
  if (page === "today") {
    return <TodayPage navigate={navigate} />;
  }
  if (page === "calendar") {
    return <div className="learning-calendar-page">
      <PageHeader eyebrow={t("calendar.eyebrow")} headingRef={headingRef} title={t("nav.calendar")} />
      <LearningCalendar navigate={navigate} />
    </div>;
  }
  if (page === "settings") {
    return (
      <>
        <div className="settings-page">
        <PageHeader eyebrow="偏好与管理" headingRef={headingRef} title={t("nav.settings")} />
        <VaultManagerPanel />
        <OjAccountsSettings />
        <details className="settings-disclosure">
          <summary id="workspace-settings">笔记目录<span>查看当前工作区的文件位置</span></summary>
          <dl className="detail-list detail-list--paths">
             <dt>题目笔记目录</dt><dd>{displayPath(workspace.problemRootPath)}</dd>
             <dt>知识库目录</dt><dd>{displayPath(workspace.knowledgeRootPath)}</dd>
          </dl>
         </details>
         <details className="settings-disclosure"><summary>备份与恢复<span>保存备份或恢复工作区数据</span></summary><ManualBackupSettings /></details>
         <WeeklyAcmBudgetSettings />
        </div>
      </>
    );
  }
  if (page === "contests") return <ContestLibraryPage navigate={navigate} />;
  if (page === "problems") return <ProblemIndex navigate={navigate} />;
  if (page === "reward") return <RewardPage />;
  return <KnowledgePage navigate={navigate} workspace={workspace} />;
}

type RewardActivationView = "loading" | "inactive" | "active" | "error";

function RewardPage() {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const activationTriggerRef = useRef<HTMLButtonElement>(null);
  const activationDialogRef = useRef<HTMLDivElement>(null);
  const activationConfirmRef = useRef<HTMLButtonElement>(null);
  const activatingRef = useRef(false);
  const [activationView, setActivationView] = useState<RewardActivationView>("loading");
  const [account, setAccount] = useState<RewardAccountSummaryDto | null>(null);
  const [accountLoading, setAccountLoading] = useState(false);
  const [accountError, setAccountError] = useState(false);
  const [customRewards, setCustomRewards] = useState<CustomRewardDto[]>([]);
  const [customRewardsLoading, setCustomRewardsLoading] = useState(false);
  const [customRewardsError, setCustomRewardsError] = useState(false);
  const [confirmationOpen, setConfirmationOpen] = useState(false);
  const [activating, setActivating] = useState(false);
  const [activationError, setActivationError] = useState(false);
  const [activationSuccess, setActivationSuccess] = useState(false);

  const loadAccount = useCallback(async () => {
    setAccountLoading(true);
    setAccountError(false);
    setAccount(null);
    try {
      setAccount(await getRewardAccountSummary());
    } catch {
      setAccountError(true);
    } finally {
      setAccountLoading(false);
    }
  }, []);

  const refreshRewardAccount = useCallback(async () => { await loadAccount(); }, [loadAccount]);

  const loadCustomRewards = useCallback(async () => {
    setCustomRewardsLoading(true);
    setCustomRewardsError(false);
    try {
      setCustomRewards(await listCustomRewards());
    } catch {
      setCustomRewardsError(true);
    } finally {
      setCustomRewardsLoading(false);
    }
  }, []);

  const loadActivation = useCallback(async () => {
    setActivationView("loading");
    setAccount(null);
    setAccountError(false);
    try {
      const state = await getRewardActivationState();
      setActivationView(state.active ? "active" : "inactive");
      if (state.active) await Promise.all([loadAccount(), loadCustomRewards()]);
    } catch {
      setActivationView("error");
    }
  }, [loadAccount, loadCustomRewards]);

  useEffect(() => { void loadActivation(); }, [loadActivation]);

  const closeConfirmation = useCallback(() => {
    if (activatingRef.current) return;
    setConfirmationOpen(false);
    setActivationError(false);
    queueMicrotask(() => activationTriggerRef.current?.focus());
  }, []);

  useEffect(() => {
    if (!confirmationOpen) return;
    const dialog = activationDialogRef.current;
    activationConfirmRef.current?.focus();
    if (!dialog) return;
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        closeConfirmation();
        return;
      }
      if (event.key !== "Tab") return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>(
        'button:not([disabled]), [tabindex]:not([tabindex="-1"])',
      )];
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, [closeConfirmation, confirmationOpen]);

  const confirmActivation = async () => {
    if (activatingRef.current) return;
    activatingRef.current = true;
    setActivating(true);
    setActivationError(false);
    setActivationSuccess(false);
    try {
      await activateReward();
      setConfirmationOpen(false);
      setActivationSuccess(true);
      await loadActivation();
    } catch {
      setActivationError(true);
    } finally {
      activatingRef.current = false;
      setActivating(false);
    }
  };

  return <>
    <PageHeader eyebrow={t("reward.account")} headingRef={headingRef} title={t("reward.pageTitle")} />
    {activationSuccess ? <p aria-live="polite" className="safe-note">{t("reward.enabled")}</p> : null}
    {activationView === "loading" ? <p aria-live="polite">{t("reward.loadingMode")}</p> : null}
    {activationView === "error" ? (
      <section className="empty-state" role="alert">
        <h2>{t("reward.unavailable")}</h2>
        <p>{t("reward.settingsUnchanged")}</p>
        <button className="secondary-action" onClick={() => void loadActivation()} type="button">{t("reward.retry")}</button>
      </section>
    ) : null}
    {activationView === "inactive" ? (
      <section aria-labelledby="reward-inactive-heading" className="content-panel">
        <h2 id="reward-inactive-heading">{t("reward.off")}</h2>
        <p>{t("reward.enableDescription")}</p>
        <p>{t("reward.retroactiveDescription")}</p>
        <button className="primary-action" onClick={() => { setActivationError(false); setConfirmationOpen(true); }} ref={activationTriggerRef} type="button">{t("reward.enableMode")}</button>
      </section>
    ) : null}
    {activationView === "active" ? (
      <>
        <section aria-labelledby="reward-account-heading" className="content-panel">
          <h2 id="reward-account-heading">{t("reward.account")}</h2>
          {accountLoading ? <p aria-live="polite">{t("reward.accountLoading")}</p> : null}
          {accountError ? <div role="alert"><p>{t("reward.accountError")}</p><button className="secondary-action" onClick={() => void loadAccount()} type="button">{t("common.retry")}</button></div> : null}
          {account ? <dl className="detail-list"><dt>{t("reward.level")}</dt><dd>{account.level}</dd><dt>{t("reward.xpLabel")}</dt><dd>{account.xp}</dd><dt>{t("reward.coin")}</dt><dd>{account.coin}</dd></dl> : null}
        </section>
        <RewardTransactions
          account={account}
          customRewards={customRewards}
          customRewardsError={customRewardsError}
          customRewardsLoading={customRewardsLoading}
          managementSlot={
            <CustomRewardManagement
              customRewards={customRewards}
              customRewardsError={customRewardsError}
              customRewardsLoading={customRewardsLoading}
              onCustomRewardsRefresh={loadCustomRewards}
            />
          }
          onCustomRewardsRefresh={loadCustomRewards}
          onTransactionResolved={refreshRewardAccount}
        />
      </>
    ) : null}
    {confirmationOpen ? (
      <div className="modal-backdrop">
        <div aria-describedby="reward-activation-description" aria-labelledby="reward-activation-title" aria-modal="true" ref={activationDialogRef} role="alertdialog">
          <h2 id="reward-activation-title">{t("reward.enableModeQuestion")}</h2>
          <p id="reward-activation-description">{t("reward.activationDescription")}</p>
          {activationError ? <p className="error-message" role="alert">{t("reward.activationError")}</p> : null}
          <div className="button-row">
            <button className="primary-action" disabled={activating} onClick={() => void confirmActivation()} ref={activationConfirmRef} type="button">{activating ? t("reward.enabling") : t("reward.enableMode")}</button>
            <button className="secondary-action" disabled={activating} onClick={closeConfirmation} type="button">{t("common.cancel")}</button>
          </div>
        </div>
      </div>
    ) : null}
  </>;
}

function CustomRewardManagement({ customRewards, customRewardsLoading, customRewardsError, onCustomRewardsRefresh }: {
  customRewards: CustomRewardDto[];
  customRewardsLoading: boolean;
  customRewardsError: boolean;
  onCustomRewardsRefresh: () => Promise<void>;
}) {
  const archiveTriggerRef = useRef<HTMLButtonElement>(null);
  const archiveDialogRef = useRef<HTMLDivElement>(null);
  const archiveConfirmRef = useRef<HTMLButtonElement>(null);
  const mutationPendingRef = useRef(false);
  const [showArchived, setShowArchived] = useState(false);
  const [name, setName] = useState("");
  const [coinCost, setCoinCost] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editName, setEditName] = useState("");
  const [editCoinCost, setEditCoinCost] = useState("");
  const [archiveTarget, setArchiveTarget] = useState<CustomRewardDto | null>(null);
  const [pending, setPending] = useState(false);
  const [mutationError, setMutationError] = useState<string | null>(null);
  const [invalidFields, setInvalidFields] = useState({ name: false, coinCost: false });
  const [createExpanded, setCreateExpanded] = useState(false);
  const closeArchive = useCallback(() => {
    if (mutationPendingRef.current) return;
    setArchiveTarget(null);
    queueMicrotask(() => archiveTriggerRef.current?.focus());
  }, []);
  useEffect(() => {
    if (!archiveTarget) return;
    archiveConfirmRef.current?.focus();
    const dialog = archiveDialogRef.current;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") { event.preventDefault(); closeArchive(); return; }
      if (event.key !== "Tab" || !dialog) return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>('button:not([disabled]), [tabindex]:not([tabindex="-1"])')];
      if (!focusable.length) return;
      const first = focusable[0]; const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [archiveTarget, closeArchive]);
  const parseCost = (value: string) => { if (!/^\d+$/.test(value)) return null; const n = Number(value); return Number.isSafeInteger(n) && n > 0 ? n : null; };
  const validate = (nextName: string, nextCost: string) => { const invalid = { name: !nextName.trim(), coinCost: parseCost(nextCost) === null }; setInvalidFields(invalid); if (invalid.name || invalid.coinCost) { setMutationError(t("reward.validation")); return null; } return { name: nextName.trim(), coinCost: Number(nextCost) }; };
  const create = async (event: FormEvent<HTMLFormElement>) => { event.preventDefault(); if (mutationPendingRef.current) return; setMutationError(null); const input = validate(name, coinCost); if (!input) return; mutationPendingRef.current = true; setPending(true); try { await createCustomReward(input); setName(""); setCoinCost(""); setInvalidFields({ name: false, coinCost: false }); await onCustomRewardsRefresh(); } catch { setMutationError(t("reward.changeError")); } finally { mutationPendingRef.current = false; setPending(false); } };
  const edit = (reward: CustomRewardDto) => { setEditingId(reward.customRewardId); setEditName(reward.name); setEditCoinCost(String(reward.coinCost)); setInvalidFields({ name: false, coinCost: false }); setMutationError(null); };
  const update = async (event: FormEvent<HTMLFormElement>, reward: CustomRewardDto) => { event.preventDefault(); if (mutationPendingRef.current) return; setMutationError(null); const values = validate(editName, editCoinCost); if (!values) return; mutationPendingRef.current = true; setPending(true); try { await updateCustomReward({ customRewardId: reward.customRewardId, ...values }); setEditingId(null); setInvalidFields({ name: false, coinCost: false }); await onCustomRewardsRefresh(); } catch { setMutationError(t("reward.editConflict")); await onCustomRewardsRefresh(); } finally { mutationPendingRef.current = false; setPending(false); } };
  const archive = async () => { if (!archiveTarget || mutationPendingRef.current) return; mutationPendingRef.current = true; setPending(true); setMutationError(null); try { await archiveCustomReward(archiveTarget.customRewardId); setArchiveTarget(null); await onCustomRewardsRefresh(); } catch { setMutationError(t("reward.changeError")); await onCustomRewardsRefresh(); } finally { mutationPendingRef.current = false; setPending(false); } };
  const visible = customRewards.filter((reward) => showArchived || reward.status === "active");
  const openCreateForm = (event: MouseEvent<HTMLButtonElement>) => {
    event.preventDefault();
    event.stopPropagation();
    const details = event.currentTarget.closest("details");
    if (details) details.open = true;
    setCreateExpanded((expanded) => !expanded);
  };
  return <details aria-labelledby="custom-rewards-heading" className="content-panel reward-management">
    <summary className="reward-section-summary">
      <div className="reward-management__summary-main"><h2 id="custom-rewards-heading">{t("reward.customRewards")}</h2><span className="reward-count" aria-label={`${customRewards.filter((reward) => reward.status === "active").length} active rewards`}>{customRewards.filter((reward) => reward.status === "active").length}</span></div>
      <div className="reward-management__toolbar">
        <label className="reward-archive-toggle" onClick={(event) => event.stopPropagation()}><input checked={showArchived} onChange={(event) => setShowArchived(event.currentTarget.checked)} type="checkbox" /> <span>{t("reward.showArchived")}</span></label>
        {!createExpanded ? <button aria-controls="custom-reward-create-form" aria-expanded={false} className="secondary-action reward-create-toggle" onClick={openCreateForm} type="button">{t("reward.newReward")}</button> : null}
      </div>
    </summary>
    <div className="reward-management__body">
    {mutationError ? <p aria-live="assertive" className="error-message" id="custom-reward-error" role="alert">{mutationError}</p> : null}
    <form aria-label={t("reward.create")} className="reward-create-form" id="custom-reward-create-form" noValidate onSubmit={create} hidden={!createExpanded}>
      <div className="reward-form-fields">
        <label>{t("reward.name")}<input aria-describedby={invalidFields.name ? "custom-reward-error" : undefined} aria-invalid={invalidFields.name} aria-label={t("reward.customNameAria")} onInput={(event) => { setName(event.currentTarget.value); if (invalidFields.name) setInvalidFields((current) => ({ ...current, name: false })); }} value={name} /></label>
        <label>{t("reward.coinCost")}<input aria-describedby={invalidFields.coinCost ? "custom-reward-error" : undefined} aria-invalid={invalidFields.coinCost} aria-label={t("reward.customCoinCostAria")} inputMode="numeric" onInput={(event) => { setCoinCost(event.currentTarget.value); if (invalidFields.coinCost) setInvalidFields((current) => ({ ...current, coinCost: false })); }} value={coinCost} /></label>
      </div>
      <div className="action-row reward-form-actions">{createExpanded ? <button className="secondary-action" disabled={pending} onClick={() => { setCreateExpanded(false); setName(""); setCoinCost(""); setInvalidFields({ name: false, coinCost: false }); setMutationError(null); }} type="button">{t("common.cancel")}</button> : null}<button className="primary-action" disabled={pending} type="submit">{t("reward.create")}</button></div>
    </form>
    {customRewardsLoading ? <p aria-live="polite">{t("reward.loadingCustom")}</p> : null}
    {customRewardsError ? <div role="alert"><p>{t("reward.customLoadError")}</p><button className="secondary-action" onClick={() => void onCustomRewardsRefresh()} type="button">{t("common.retry")}</button></div> : null}
    {!customRewardsLoading && !customRewardsError && visible.length === 0 ? <p>{showArchived ? t("reward.noCustomAll") : t("reward.noCustomActive")}</p> : null}
    {!customRewardsLoading && !customRewardsError && visible.length > 0 ? <ul className="reward-list">{visible.map((reward) => <li className="reward-item" key={reward.customRewardId}><div className="reward-item__details"><strong>{reward.name}</strong><span>{t("reward.coinCostValue", { cost: reward.coinCost })}</span>{reward.status === "archived" ? <span className="reward-item__status">{t("reward.archived")}</span> : null}</div>{reward.status === "active" ? <div className="action-row reward-item__actions"><button className="secondary-action" onClick={() => edit(reward)} type="button">{t("reward.edit")}</button><button className="danger-action reward-archive-action" onClick={(event) => { archiveTriggerRef.current = event.currentTarget; setArchiveTarget(reward); }} type="button">{t("reward.archive")}</button></div> : null}{editingId === reward.customRewardId ? <form className="reward-edit-form" noValidate onSubmit={(event) => void update(event, reward)}><div className="reward-form-fields"><label>{t("reward.name")}<input aria-describedby={invalidFields.name ? "custom-reward-error" : undefined} aria-invalid={invalidFields.name} aria-label={t("reward.editNameAria")} onInput={(event) => { setEditName(event.currentTarget.value); if (invalidFields.name) setInvalidFields((current) => ({ ...current, name: false })); }} value={editName} /></label><label>{t("reward.coinCost")}<input aria-describedby={invalidFields.coinCost ? "custom-reward-error" : undefined} aria-invalid={invalidFields.coinCost} aria-label={t("reward.editCoinCostAria")} onInput={(event) => { setEditCoinCost(event.currentTarget.value); if (invalidFields.coinCost) setInvalidFields((current) => ({ ...current, coinCost: false })); }} value={editCoinCost} /></label></div><div className="action-row reward-form-actions"><button className="primary-action" disabled={pending} type="submit">{t("reward.saveChanges")}</button><button className="secondary-action" disabled={pending} onClick={() => { setEditingId(null); setInvalidFields({ name: false, coinCost: false }); setMutationError(null); }} type="button">{t("common.cancel")}</button></div></form> : null}</li>)}</ul> : null}
    </div>
    {archiveTarget ? <div className="modal-backdrop"><div aria-describedby="archive-reward-description" aria-labelledby="archive-reward-title" aria-modal="true" ref={archiveDialogRef} role="alertdialog"><h2 id="archive-reward-title">{t("reward.archiveQuestion", { name: archiveTarget.name })}</h2><p id="archive-reward-description">{t("reward.archiveWarning")}</p><div className="button-row"><button className="danger-action" disabled={pending} onClick={() => void archive()} ref={archiveConfirmRef} type="button">{pending ? t("reward.archiving") : t("reward.archiveReward")}</button><button className="secondary-action" disabled={pending} onClick={closeArchive} type="button">{t("common.cancel")}</button></div></div></div> : null}
  </details>;
}
function rewardErrorCode(error: unknown): string {
  if (typeof error === "string") return error;
  if (error && typeof error === "object" && "message" in error && typeof error.message === "string") return error.message;
  return "unknown";
}

function transactionMessage(error: unknown, kind: "redeem" | "refund"): string {
  const code = rewardErrorCode(error);
  if (code === "reward_inactive") return t("reward.errorInactive");
  if (code === "custom_reward_not_found") return t("reward.errorNotFound");
  if (code === "custom_reward_archived") return t("reward.errorArchived");
  if (kind === "refund" && code === "redemption_not_found") return t("reward.errorRedemptionMissing");
  if (kind === "refund" && code === "already_refunded") return t("reward.errorAlreadyRefunded");
  if (kind === "redeem" && code === "insufficient_coin") return t("reward.errorInsufficient");
  if (kind === "redeem" && code === "redemption_intent_conflict") return t("reward.errorRedemptionConflict");
  if (kind === "refund" && code === "refund_intent_conflict") return t("reward.errorRefundConflict");
  if (code === "reward_integrity_violation") return t("reward.errorIntegrity");
  if (code === "reward_persistence_unavailable" || code === "reward_database_failure") return t("reward.errorStorage");
  return kind === "redeem" ? t("reward.errorRedeem") : t("reward.errorRefund");
}

function formatRewardDate(value: string): string {
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString("zh-CN");
}

function RewardTransactions({ account, customRewards, customRewardsLoading, customRewardsError, managementSlot, onCustomRewardsRefresh, onTransactionResolved }: {
  account: RewardAccountSummaryDto | null;
  customRewards: CustomRewardDto[];
  customRewardsLoading: boolean;
  customRewardsError: boolean;
  managementSlot: ReactNode;
  onCustomRewardsRefresh: () => Promise<void>;
  onTransactionResolved: () => void;
}) {
  const triggerRef = useRef<HTMLButtonElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);
  const confirmRef = useRef<HTMLButtonElement>(null);
  const pendingRef = useRef(false);
  const redeemIntentRef = useRef<{ reward: CustomRewardDto; id: string } | null>(null);
  const refundIntentRef = useRef<{ item: RedemptionHistoryItemDto; id: string } | null>(null);
  const [history, setHistory] = useState<RedemptionHistoryItemDto[]>([]);
  const [historyLoading, setHistoryLoading] = useState(true);
  const [historyError, setHistoryError] = useState(false);
  const [transaction, setTransaction] = useState<"redeem" | "refund" | null>(null);
  const [transactionError, setTransactionError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);
  const loadHistory = useCallback(async () => { setHistoryLoading(true); setHistoryError(false); try { setHistory(await getRewardRedemptionHistory()); } catch { setHistoryError(true); } finally { setHistoryLoading(false); } }, []);
  useEffect(() => { void loadHistory(); }, [loadHistory]);
  const close = useCallback(() => {
    if (pendingRef.current) return;
    setTransaction(null); setTransactionError(null); redeemIntentRef.current = null; refundIntentRef.current = null;
    queueMicrotask(() => triggerRef.current?.focus());
  }, []);
  useEffect(() => {
    if (!transaction) return;
    confirmRef.current?.focus();
    const dialog = dialogRef.current;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") { event.preventDefault(); close(); return; }
      if (event.key !== "Tab" || !dialog) return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>('button:not([disabled]), [tabindex]:not([tabindex="-1"])')];
      if (!focusable.length) return;
      const first = focusable[0]; const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [close, transaction]);
  const beginRedeem = (reward: CustomRewardDto, event: MouseEvent<HTMLButtonElement>) => { triggerRef.current = event.currentTarget; redeemIntentRef.current = { reward, id: createRewardIntentId() }; setTransactionError(null); setTransaction("redeem"); };
  const beginRefund = (item: RedemptionHistoryItemDto, event: MouseEvent<HTMLButtonElement>) => { triggerRef.current = event.currentTarget; refundIntentRef.current = { item, id: createRewardIntentId() }; setTransactionError(null); setTransaction("refund"); };
  const refresh = async () => { await Promise.all([onCustomRewardsRefresh(), loadHistory()]); await onTransactionResolved(); };
  const confirm = async () => {
    if (!transaction || pendingRef.current) return;
    pendingRef.current = true; setPending(true); setTransactionError(null);
    try {
      if (transaction === "redeem") {
        const intent = redeemIntentRef.current;
        if (!intent) return;
        const result: RedemptionResultDto = await redeemCustomReward({ redemptionId: intent.id, customRewardId: intent.reward.customRewardId });
        setTransaction(null); redeemIntentRef.current = null; await refresh();
        setTransactionError(null);
      } else {
        const intent = refundIntentRef.current;
        if (!intent) return;
        await refundCustomReward({ refundId: intent.id, redemptionId: intent.item.redemptionId });
        setTransaction(null); refundIntentRef.current = null; await refresh();
      }
      queueMicrotask(() => triggerRef.current?.focus());
    } catch (error) { setTransactionError(transactionMessage(error, transaction)); }
    finally { pendingRef.current = false; setPending(false); }
  };
  const activeRewards = customRewards.filter((reward) => reward.status === "active");
  const [rewardsExpanded, setRewardsExpanded] = useState(false);
  const visibleRewards = rewardsExpanded ? activeRewards : activeRewards.slice(0, 6);
  const activeTransaction = transaction === "redeem" ? redeemIntentRef.current : null;
  const refundTransaction = transaction === "refund" ? refundIntentRef.current : null;
  const transactionTitle = transaction === "redeem"
    ? t("reward.redeemQuestion", { name: activeTransaction?.reward.name ?? "" })
    : t("reward.refundQuestion", { name: refundTransaction?.item.rewardName ?? "" });
  const transactionDescription = transaction === "redeem"
    ? t("reward.redeemDescription", { cost: activeTransaction?.reward.coinCost ?? 0 })
    : t("reward.refundDescription", { cost: refundTransaction?.item.coinCostPaid ?? 0, date: formatRewardDate(refundTransaction?.item.redeemedAtUtc ?? "") });
  return <>
    <section aria-labelledby="reward-actions-heading" className="content-panel reward-redemption"><div className="statement-heading-row"><h2 id="reward-actions-heading">{t("reward.redeemRewards")}</h2>{account ? <span className="reward-balance">{t("reward.coin")}: {account.coin}</span> : null}</div>{customRewardsLoading ? <p aria-live="polite">{t("reward.loadingCustom")}</p> : null}{customRewardsError ? <div role="alert"><p>{t("reward.customLoadError")}</p><button className="secondary-action" onClick={() => void onCustomRewardsRefresh()} type="button">{t("common.retry")}</button></div> : null}{!customRewardsLoading && !customRewardsError && activeRewards.length === 0 ? <p>{t("reward.noCustomActive")}</p> : null}{!customRewardsLoading && !customRewardsError && activeRewards.length > 0 ? <><ul className="reward-grid">{visibleRewards.map((reward) => { const insufficient = account !== null && account.coin < reward.coinCost; const descriptionId = "reward-insufficient-" + reward.customRewardId; return <li className="reward-card" key={reward.customRewardId}><strong>{reward.name}</strong><span>{t("reward.coinCostValue", { cost: reward.coinCost })}</span><button aria-describedby={insufficient ? descriptionId : undefined} aria-label={`${t("reward.redeem")} ${reward.name}`} className="primary-action" disabled={insufficient || pending} onClick={(event) => beginRedeem(reward, event)} type="button">{t("reward.redeem")}</button>{insufficient ? <span className="sr-only" id={descriptionId}>{t("reward.notEnoughCoin")}</span> : null}</li>; })}</ul>{activeRewards.length > 6 ? <button className="secondary-action reward-expand" onClick={() => setRewardsExpanded((expanded) => !expanded)} type="button">{rewardsExpanded ? t("reward.collapse") : t("reward.viewAll", { count: activeRewards.length })}</button> : null}</> : null}</section>
    {managementSlot}
    <details className="content-panel reward-history"><summary className="reward-section-summary"><h2 id="redemption-history-heading">{t("reward.redemptionHistory")}</h2><span>{history.length}</span></summary><div className="reward-history__body">{historyLoading ? <p aria-live="polite">{t("reward.historyLoading")}</p> : null}{historyError ? <div role="alert"><p>{t("reward.historyError")}</p><button className="secondary-action" onClick={() => void loadHistory()} type="button">{t("reward.retryHistory")}</button></div> : null}{!historyLoading && !historyError && history.length === 0 ? <p>{t("reward.noRedemptions")}</p> : null}{!historyLoading && !historyError && history.length > 0 ? <ul className="detail-list">{history.map((item) => <li key={item.redemptionId}><div><strong>{item.rewardName}</strong><span>{t("reward.coinPaidValue", { cost: item.coinCostPaid })}</span><span>{t("reward.redeemed", { date: formatRewardDate(item.redeemedAtUtc) })}</span><span>{item.refundedAtUtc ? t("reward.refunded", { date: formatRewardDate(item.refundedAtUtc) }) : t("reward.notRefunded")}</span></div>{item.refundId === null ? <button className="secondary-action" onClick={(event) => beginRefund(item, event)} type="button">{t("reward.refund")}</button> : <span aria-label={t("reward.refundedStatus")} className="safe-note">{t("reward.refundedStatus")}</span>}</li>)}</ul> : null}</div></details>
    {transaction ? <div className="modal-backdrop"><div aria-describedby="reward-transaction-description" aria-labelledby="reward-transaction-title" aria-modal="true" ref={dialogRef} role="alertdialog"><h2 id="reward-transaction-title">{transactionTitle}</h2><p id="reward-transaction-description">{transactionDescription}</p>{transactionError ? <p className="error-message" role="alert">{transactionError}</p> : null}<div className="button-row"><button className="primary-action" disabled={pending} onClick={() => void confirm()} ref={confirmRef} type="button">{pending ? (transaction === "redeem" ? t("reward.redeeming") : t("reward.refunding")) : (transaction === "redeem" ? t("reward.redeemReward") : t("reward.refundReward"))}</button><button className="secondary-action" disabled={pending} onClick={close} type="button">{t("common.cancel")}</button></div></div></div> : null}
  </>;
}

function ManualBackupSettings() {
  const [preview, setPreview] = useState<ManualBackupPreviewDto | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [inventory, setInventory] = useState<BackupInventoryDto | null>(null);
  const prepare = async () => {
    try { setPreview(await previewManualBackup()); setMessage(null); }
    catch (cause) { setMessage(getErrorPresentation(cause, "load")); }
  };
  const backup = async () => {
    setBusy(true);
    try {
      const result = await createManualBackup();
      setMessage(`备份已创建：${displayPath(result.path)}`);
      setPreview(null);
      setInventory(await loadBackupInventory());
    } catch {
      setMessage(getErrorPresentation(new Error("backup_save_failed"), "save") + " 未发布不完整的备份。");
    } finally { setBusy(false); }
  };
  const inspect = async () => {
    try { setInventory(await loadBackupInventory()); setMessage(null); }
    catch (cause) { setMessage(getErrorPresentation(cause, "load")); }
  };
  return (
    <section aria-labelledby="manual-backup" className="content-panel">
       <h2 id="manual-backup">系统事实备份</h2>
       <p>创建与 SQLite 一致的快照，不会复制或修改 Markdown 文件。</p>
       <button className="secondary-action" onClick={() => void prepare()} type="button">预览手动备份</button>
       <button className="secondary-action" onClick={() => void inspect()} type="button">查看备份清单</button>
      {preview ? <div role="alertdialog">
        <p>数据库结构版本 {preview.schemaVersion}；目标目录 <code>{displayPath(preview.backupDirectory)}</code>；文件名前缀 <code>{preview.filenamePrefix}</code>。</p>
        <button disabled={busy} onClick={() => void backup()} type="button">{busy ? "正在创建备份…" : "创建备份"}</button>
      </div> : null}
      {message ? <p aria-live="polite" className="safe-note">{message}</p> : null}
      {inventory ? <div>
        <p>保留预览：保留 {inventory.dailyKeep} 个每日快照和 {inventory.weeklyKeep} 个每周快照。手动备份和迁移备份受保护。</p>
         {inventory.entries.length === 0 ? <p>没有已发布的备份。</p> : <ul className="backup-inventory">
          {inventory.entries.map((entry) => <li key={entry.path}>
            <code>{displayPath(entry.path)}</code><span>{entry.category} · {entry.integrityVerified ? "完整性已验证" : "完整性验证失败"} · {entry.retention}</span>
          </li>)}
        </ul>}
      </div> : null}
    </section>
  );
}

const knowledgeLevels: Array<[KnowledgeUnderstandingLevel, string]> = [
  ["notLearned", "未学"],
  ["vague", "学过但模糊"],
  ["basic", "基本理解"],
  ["proficient", "熟练使用"],
  ["deep", "深入理解"],
];

function knowledgeLevelLabel(level: KnowledgeUnderstandingLevel): string {
  return knowledgeLevels.find(([value]) => value === level)?.[1] ?? level;
}

function KnowledgePage({ navigate, workspace }: { navigate: Navigate; workspace: ConfiguredWorkspace }) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const detailHeadingRef = useRef<HTMLHeadingElement>(null);
  const indexRequest = useRef(0);
  const detailRequest = useRef(0);
  const [nodes, setNodes] = useState<KnowledgeNodeDto[]>([]);
  const [anomalies, setAnomalies] = useState<KnowledgeNodeDto[]>([]);
  const [identityConflicts, setIdentityConflicts] = useState<KnowledgeIdentityConflictDto[]>([]);
  const [query, setQuery] = useState("");
  const [appliedQuery, setAppliedQuery] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [detail, setDetail] = useState<KnowledgeDetailDto | null>(null);
  const [pendingNoteId, setPendingNoteId] = useState<string | null>(null);
  const [detailError, setDetailError] = useState(false);
  const [selectedLevel, setSelectedLevel] = useState<KnowledgeUnderstandingLevel>("notLearned");
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [reevaluation, setReevaluation] = useState<{ shouldSuggest: boolean; qualifyingProblemCount: number } | null>(null);
  const [repairingNodeId, setRepairingNodeId] = useState<string | null>(null);
  const [relocationCandidates, setRelocationCandidates] = useState<Record<string, KnowledgeRelocationCandidateDto[]>>({});
  const [confirmingDeletedNodeId, setConfirmingDeletedNodeId] = useState<string | null>(null);
  const [deletePreviewNodeId, setDeletePreviewNodeId] = useState<string | null>(null);
  const [resolvingConflict, setResolvingConflict] = useState(false);
  const [openingGraph, setOpeningGraph] = useState(false);
  const [graphNotice, setGraphNotice] = useState<string | null>(null);

  const refresh = useCallback(async (nextQuery: string) => {
    const request = ++indexRequest.current;
    setLoading(true);
    setError(null);
    try {
      const index = await loadKnowledgeIndex(nextQuery);
      if (indexRequest.current !== request) return;
      setAppliedQuery(nextQuery);
      setNodes(index.nodes);
      setAnomalies(index.locationAnomalies);
      setIdentityConflicts(index.identityConflicts ?? []);
    } catch {
      if (indexRequest.current === request) setError("无法读取知识库索引，请重试。");
    } finally {
      if (indexRequest.current === request) setLoading(false);
    }
  }, []);

  useEffect(() => { void refresh(""); }, [refresh]);

  const openNoteId = detail?.node.knowledgeNodeId;
  useEffect(() => {
    if (!openNoteId) return;
    detailHeadingRef.current?.focus({ preventScroll: true });
    detailHeadingRef.current?.scrollIntoView?.({ block: "nearest" });
  }, [openNoteId]);

  const openDetail = async (node: KnowledgeNodeDto) => {
    const request = ++detailRequest.current;
    setDetail(null);
    setDetailError(false);
    setPendingNoteId(node.knowledgeNodeId);
    setMessage(null);
    setReevaluation(null);
    try {
      const next = await loadKnowledgeDetail(node.knowledgeNodeId);
      if (detailRequest.current !== request) return;
      setDetail(next);
      setPendingNoteId(null);
      setSelectedLevel(next.understanding?.current ?? "notLearned");
    } catch {
      if (detailRequest.current === request) {
        setPendingNoteId(null);
        setDetailError(true);
      }
      return;
    }
    const suggestion = await loadKnowledgeReevaluationSuggestion(node.knowledgeNodeId).catch(() => null);
    if (detailRequest.current === request) setReevaluation(suggestion);
  };

  const confirmUnderstanding = async () => {
    if (!detail) return;
    const request = detailRequest.current;
    setSaving(true);
    setMessage(null);
    try {
      const understanding = await confirmKnowledgeUnderstanding(detail.node.knowledgeNodeId, selectedLevel);
      if (detailRequest.current !== request) return;
      setDetail({ ...detail, understanding });
      setMessage(t("knowledge.confirmStatus"));
    } catch {
      if (detailRequest.current === request) setMessage(t("errors.unknown"));
    } finally {
      setSaving(false);
    }
  };

  const findKnowledgeRelocationCandidates = async (knowledgeNodeId: string) => {
    setError(null);
    try {
      const candidates = await loadKnowledgeRelocationCandidates(knowledgeNodeId);
      setRelocationCandidates((current) => ({ ...current, [knowledgeNodeId]: candidates }));
    } catch {
      setError("无法重新读取知识文件的可能位置。");
    }
  };

  const confirmKnowledgeRelocation = async (knowledgeNodeId: string, vaultRelativePath: string) => {
    setRepairingNodeId(knowledgeNodeId);
    setError(null);
    try {
      await rebindKnowledgeNode(knowledgeNodeId, vaultRelativePath);
      setRelocationCandidates((current) => {
        const next = { ...current };
        delete next[knowledgeNodeId];
        return next;
      });
      await refresh(appliedQuery);
    } catch {
      setError("知识文件位置无法重新绑定，现有绑定没有改变。");
    } finally {
      setRepairingNodeId(null);
    }
  };

  const confirmKnowledgeDeleted = async (knowledgeNodeId: string) => {
    setConfirmingDeletedNodeId(knowledgeNodeId);
    setError(null);
    try {
      await confirmKnowledgeMarkdownDeleted(knowledgeNodeId);
      setDeletePreviewNodeId(null);
      setRelocationCandidates((current) => {
        const next = { ...current };
        delete next[knowledgeNodeId];
        return next;
      });
      await refresh(appliedQuery);
    } catch {
      setError("无法确认删除，知识身份和历史已保留。");
    } finally {
      setConfirmingDeletedNodeId(null);
    }
  };

  const resolveIdentityConflict = async (conflict: KnowledgeIdentityConflictDto, restoreOldIdentity: boolean) => {
    setResolvingConflict(true);
    setError(null);
    try {
      await resolveKnowledgeIdentityConflict(
        conflict.historicalKnowledgeNodeId,
        conflict.candidateVaultRelativePath,
        restoreOldIdentity,
      );
      await refresh(appliedQuery);
    } catch {
      setError("确认前知识身份冲突已发生变化，没有重新分配任何内容。");
    } finally {
      setResolvingConflict(false);
    }
  };

  const openGraph = async () => {
    setOpeningGraph(true);
    setError(null);
    setGraphNotice(null);
    try {
      const result: ObsidianGraphOpenResult = await openObsidianGraph();
      if (result === "submittedUnconfirmed") setGraphNotice(t("knowledge.graphSubmittedUnconfirmed"));
    } catch (error) {
      setError(error === "obsidian_cli_disabled" ? t("knowledge.graphCliDisabled") : t("knowledge.graphOpenError"));
    } finally {
      setOpeningGraph(false);
    }
  };

  return (
    <>
      <PageHeader eyebrow="Obsidian 笔记" headingRef={headingRef} title="知识库" />
      <section aria-labelledby="knowledge-index-title" className="content-panel knowledge-index">
        <div className="knowledge-toolbar">
          <h2 id="knowledge-index-title">知识库索引</h2>
          <div className="knowledge-toolbar-actions">
            <button className="secondary-action" disabled={loading} onClick={() => void refresh(appliedQuery)} type="button">{loading ? "正在读取…" : "重新索引"}</button>
            <button className="secondary-action" disabled={openingGraph} onClick={() => void openGraph()} type="button">{openingGraph ? t("knowledge.openingGraph") : t("knowledge.openGraph")}</button>
          </div>
        </div>
        {error ? <p aria-live="polite" className="error-copy">{error}</p> : null}
        {graphNotice ? <p aria-live="polite" className="safe-note">{graphNotice}</p> : null}
        <div className="knowledge-library">
          <div className="knowledge-library-index">
            <form className="knowledge-search" onSubmit={(event) => { event.preventDefault(); void refresh(query.trim()); }}>
              <label className="sr-only" htmlFor="knowledge-search">搜索笔记名称或路径</label>
              <div>
                <input id="knowledge-search" onInput={(event) => setQuery(event.currentTarget.value)} placeholder="搜索笔记名称或路径" type="search" value={query} />
                <button className="secondary-action" disabled={loading} type="submit">搜索</button>
                {appliedQuery ? <button className="secondary-action" disabled={loading} onClick={() => { setQuery(""); void refresh(""); }} type="button">清空</button> : null}
              </div>
            </form>
            {nodes.length > 0 ? (
              <KnowledgeIndexList key={appliedQuery} knowledgePath={workspace.knowledgeRootPath} nodes={nodes} onOpen={(node) => void openDetail(node)} selectedId={pendingNoteId ?? openNoteId ?? null} vaultPath={workspace.activeVaultPath} />
            ) : null}
            {!loading && !error && nodes.length === 0 ? <p className="safe-note">{appliedQuery ? "没有找到匹配的笔记。" : "知识库里还没有 Markdown 笔记。"}</p> : null}
          </div>
          {detail ? (
            <section aria-labelledby="knowledge-detail-title" className="knowledge-detail">
              <div className="knowledge-toolbar">
                <div>
                  <h2 id="knowledge-detail-title" ref={detailHeadingRef} tabIndex={-1}>{detail.node.displayName}</h2>
                  <p className="knowledge-note-path">{detail.node.vaultRelativePath}</p>
                </div>
                <button className="secondary-action" onClick={() => void openKnowledgeInObsidian(detail.node.knowledgeNodeId).catch(() => setMessage("Obsidian 无法打开此文件。"))} type="button">在 Obsidian 中打开</button>
              </div>
              <div className="knowledge-understanding">
                <label>当前理解程度<select aria-label="当前理解程度" onChange={(event) => setSelectedLevel(event.currentTarget.value as KnowledgeUnderstandingLevel)} value={selectedLevel}>{knowledgeLevels.map(([value, label]) => <option key={value} value={value}>{label}</option>)}</select></label>
                <button className="secondary-action" disabled={saving} onClick={() => void confirmUnderstanding()} type="button">{saving ? "正在保存…" : "确认状态"}</button>
                {detail.understanding ? <p>历史最高：<strong>{knowledgeLevelLabel(detail.understanding.historicalHighest)}</strong> · 首次达到 {detail.understanding.firstReachedHighestOn}</p> : <p>尚未有用户确认的状态。</p>}
                {reevaluation?.shouldSuggest ? <p aria-live="polite" className="safe-note">建议重新评估此知识状态：{reevaluation.qualifyingProblemCount} 道相关题目获得了新的“真会”复习证据。当前状态没有改变。</p> : null}
                {message ? <p aria-live="polite" className="safe-note">{message}</p> : null}
              </div>
              <KnowledgeNeighborList heading="指向的知识" nodes={detail.outgoing} onOpen={openDetail} />
              <KnowledgeNeighborList heading="引用此知识" nodes={detail.incoming} onOpen={openDetail} />
              {detail.relatedProblems.length > 0 ? (
                <div>
                  <h3>相关题目</h3>
                  <ul>{detail.relatedProblems.map((problem) => <li key={problem.problemId}><button className="list-link" onClick={() => navigate(`/problems/id/${problem.problemId}`)} type="button"><strong>{displayProblemTitle("", problem.title)}</strong></button></li>)}</ul>
                </div>
              ) : null}
              {detail.outgoing.length + detail.incoming.length + detail.relatedProblems.length === 0 ? <p className="knowledge-note-path">暂无关联笔记或题目。</p> : null}
            </section>
          ) : (
            <div className="knowledge-detail-placeholder">
              <p aria-live="polite" className={detailError ? "error-copy" : undefined}>{detailError ? "无法读取笔记详情，请重新打开。" : pendingNoteId ? "正在读取笔记…" : "选择一篇笔记查看详情。"}</p>
            </div>
          )}
        </div>
        {anomalies.length > 0 ? (
          <div className="recovery-actions">
            <p className="error-copy">有 {anomalies.length} 个已绑定的知识节点位置异常，需要恢复。</p>
            <ul className="knowledge-node-list">
              {anomalies.map((node) => (
                <li key={node.knowledgeNodeId}>
                  <strong>{node.displayName}</strong><span>{node.vaultRelativePath}</span>
                  <button className="secondary-action" onClick={() => void findKnowledgeRelocationCandidates(node.knowledgeNodeId)} type="button">查找可能的位置</button>
                  {relocationCandidates[node.knowledgeNodeId] ? (
                    <ul>
                      {relocationCandidates[node.knowledgeNodeId].map((candidate) => (
                        <li key={candidate.vaultRelativePath}>
                          <code>{candidate.vaultRelativePath}</code>{candidate.occupied ? <span>已绑定到其他主对象</span> : null}
                          <button disabled={candidate.occupied || repairingNodeId !== null} onClick={() => void confirmKnowledgeRelocation(node.knowledgeNodeId, candidate.vaultRelativePath)} type="button">使用此 Markdown</button>
                        </li>
                      ))}
                    </ul>
                  ) : null}
                  {deletePreviewNodeId === node.knowledgeNodeId ? (
                    <div role="alertdialog" aria-labelledby={`confirm-knowledge-delete-${node.knowledgeNodeId}`}>
                      <h3 id={`confirm-knowledge-delete-${node.knowledgeNodeId}`}>{t("knowledge.deleteQuestion")}</h3>
                      <p>{t("knowledge.deleteDescription")}</p>
                      <button disabled={confirmingDeletedNodeId !== null} onClick={() => setDeletePreviewNodeId(null)} type="button">{t("common.cancel")}</button>
                      <button className="danger-action" disabled={confirmingDeletedNodeId !== null} onClick={() => void confirmKnowledgeDeleted(node.knowledgeNodeId)} type="button">
                        {confirmingDeletedNodeId === node.knowledgeNodeId ? t("problem.revalidating") : t("problem.confirmDeleted")}
                      </button>
                    </div>
                  ) : <button className="danger-action" onClick={() => setDeletePreviewNodeId(node.knowledgeNodeId)} type="button">{t("problem.confirmFileDeleted")}</button>}
                </li>
              ))}
            </ul>
          </div>
        ) : null}
        {identityConflicts.length > 0 ? (
          <div className="recovery-actions">
            <p className="error-copy">某个 Markdown 名称与之前删除的知识节点相同，系统没有自动猜测其身份。</p>
            <ul className="knowledge-node-list">
              {identityConflicts.map((conflict) => (
                <li key={`${conflict.historicalKnowledgeNodeId}:${conflict.candidateVaultRelativePath}`}>
                  <strong>{conflict.displayName}</strong><span>{conflict.candidateVaultRelativePath}</span>
                  <p>恢复旧节点会保留历史身份和理解状态；无论选择哪一种，当前关系都只会根据这份 Markdown 重新建立。</p>
                  <button disabled={resolvingConflict} onClick={() => void resolveIdentityConflict(conflict, true)} type="button">恢复旧知识节点</button>
                  <button disabled={resolvingConflict} onClick={() => void resolveIdentityConflict(conflict, false)} type="button">创建新知识节点</button>
                </li>
              ))}
            </ul>
          </div>
        ) : null}
      </section>
    </>
  );
}

function KnowledgeNeighborList({ heading, nodes, onOpen }: { heading: string; nodes: KnowledgeNodeDto[]; onOpen: (node: KnowledgeNodeDto) => Promise<void> }) {
  if (nodes.length === 0) return null;
  return <div><h3>{heading}</h3><ul>{nodes.map((node) => <li key={node.knowledgeNodeId}><button className="list-link" onClick={() => void onOpen(node)} type="button"><strong>{node.displayName}</strong><span>{node.vaultRelativePath}</span></button></li>)}</ul></div>;
}

const weekBudgetFields: Array<[keyof WeeklyAcmBudgetDto, string]> = [
  ["monday", "星期一"], ["tuesday", "星期二"], ["wednesday", "星期三"],
  ["thursday", "星期四"], ["friday", "星期五"], ["saturday", "星期六"], ["sunday", "星期日"],
];

function WeeklyAcmBudgetSettings() {
  const [draft, setDraft] = useState<Record<keyof WeeklyAcmBudgetDto, string>>({
    monday: "", tuesday: "", wednesday: "", thursday: "", friday: "", saturday: "", sunday: "",
  });
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    void loadWeeklyAcmBudget()
      .then((schedule) => setDraft(Object.fromEntries(weekBudgetFields.map(([key]) => [key, schedule[key] === null ? "" : String(schedule[key])])) as Record<keyof WeeklyAcmBudgetDto, string>))
      .catch(() => setMessage(t("today.budgetLoadError")))
      .finally(() => setLoading(false));
  }, []);

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); setMessage(null);
    const schedule = {} as WeeklyAcmBudgetDto;
    for (const [key] of weekBudgetFields) {
      const value = draft[key].trim();
      const minutes = value === "" ? null : Number(value);
      if (minutes !== null && (!Number.isInteger(minutes) || minutes < 0)) {
        setMessage(t("today.budgetValidation"));
        return;
      }
      schedule[key] = minutes;
    }
    setSaving(true);
    try {
      const saved = await saveWeeklyAcmBudget(schedule);
      setDraft(Object.fromEntries(weekBudgetFields.map(([key]) => [key, saved[key] === null ? "" : String(saved[key])])) as Record<keyof WeeklyAcmBudgetDto, string>);
      setMessage(t("today.budgetSaved"));
    } catch { setMessage(t("today.budgetSaveError")); }
    finally { setSaving(false); }
  };

  return <section aria-labelledby="weekly-acm-budget" className="content-panel"><h2 id="weekly-acm-budget">{t("today.weeklyBudget")}</h2><p>{t("today.weeklyBudgetHelp")}</p>{loading ? <p>{t("today.loadingPlan")}</p> : <form className="weekly-budget-form" noValidate onSubmit={submit}><div>{weekBudgetFields.map(([key, label]) => <label key={key}>{label}<input aria-label={t("today.budgetAria", { day: label })} min="0" onInput={(event) => { const value = event.currentTarget.value; setDraft((current) => ({ ...current, [key]: value })); }} placeholder="未设置" type="number" value={draft[key]} /></label>)}</div><button className="primary-action" disabled={saving} type="submit">{saving ? "保存中…" : t("today.saveBudget")}</button></form>}{message ? <p aria-live="polite" className="safe-note">{message}</p> : null}</section>;
}

function TodayPage({ navigate }: { navigate: Navigate }) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [snapshot, setSnapshot] = useState<TodaySnapshotDto | null>(null);
  const [needsBudget, setNeedsBudget] = useState(false);
  const [initialBudgetDraft, setInitialBudgetDraft] = useState("60");
  const [budgetDraft, setBudgetDraft] = useState("60");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [announcement, setAnnouncement] = useState<string | null>(null);
  const [busyEntry, setBusyEntry] = useState<string | null>(null);
  const [replan, setReplan] = useState<TodayReplanPreviewDto | null>(null);
  const [suggestions, setSuggestions] = useState<TodayExtraSuggestionsPreviewDto | null>(null);
  const draggedEntryIdRef = useRef<string | null>(null);
  const pointerTargetEntryIdRef = useRef<string | null>(null);
  const replanDialogRef = useRef<HTMLDivElement>(null);
  const replanApplyRef = useRef<HTMLButtonElement>(null);
  const replanTriggerRef = useRef<HTMLButtonElement>(null);

  const refreshSuggestions = useCallback(async (next: TodaySnapshotDto) => {
    if (next.entries.length > 0 && next.entries.every((entry) => entry.status === "completed")) {
      setSuggestions(await loadTodayExtraSuggestions());
    } else {
      setSuggestions(null);
    }
  }, []);

  const load = useCallback(async (create = false) => {
    setLoading(true); setError(null);
    try {
      const next = await loadToday(create ? Number(initialBudgetDraft) : null);
      if (!next) { setNeedsBudget(true); setSnapshot(null); return; }
      setNeedsBudget(false);
      setSnapshot(next); setBudgetDraft(String(next.budgetMinutes));
      await refreshSuggestions(next);
    } catch (cause) { setError(todayErrorMessage(cause)); }
    finally { setLoading(false); }
  }, [initialBudgetDraft, refreshSuggestions]);

  useEffect(() => { void load(false); }, []);

  const commitSnapshot = async (next: TodaySnapshotDto, nextAnnouncement?: string) => {
    const closingReplan = replan !== null;
    setSnapshot(next); setBudgetDraft(String(next.budgetMinutes)); setReplan(null); setError(null);
    setAnnouncement(nextAnnouncement ?? null);
    if (closingReplan) queueMicrotask(() => replanTriggerRef.current?.focus());
    await refreshSuggestions(next);
  };

  const move = async (index: number, offset: -1 | 1) => {
    if (!snapshot) return;
    const target = index + offset;
    if (target < 0 || target >= snapshot.entries.length) return;
    const ids = snapshot.entries.map((entry) => entry.entryId);
    [ids[index], ids[target]] = [ids[target], ids[index]];
    try { await commitSnapshot(await reorderToday(snapshot.planId, ids), t("today.orderUpdated")); }
    catch (cause) { setError(todayErrorMessage(cause)); }
  };

  const dropEntry = async (targetEntryId: string) => {
    const sourceEntryId = draggedEntryIdRef.current;
    if (!snapshot || !sourceEntryId || sourceEntryId === targetEntryId) {
      draggedEntryIdRef.current = null;
      return;
    }
    const ids = snapshot.entries.map((entry) => entry.entryId);
    const from = ids.indexOf(sourceEntryId);
    const target = ids.indexOf(targetEntryId);
    if (from < 0 || target < 0) { draggedEntryIdRef.current = null; return; }
    const [moved] = ids.splice(from, 1);
    ids.splice(target, 0, moved);
    draggedEntryIdRef.current = null;
    try { await commitSnapshot(await reorderToday(snapshot.planId, ids), t("today.orderUpdated")); }
    catch (cause) { setError(todayErrorMessage(cause)); }
  };

  const clearPointerDrag = () => {
    draggedEntryIdRef.current = null;
    pointerTargetEntryIdRef.current = null;
    document.querySelectorAll(".today-entry--dragging, .today-entry--drop-target")
      .forEach((item) => item.classList.remove("today-entry--dragging", "today-entry--drop-target"));
  };

  const startPointerDrag = (event: React.PointerEvent<HTMLButtonElement>, entryId: string) => {
    if (event.button !== 0) return;
    event.preventDefault();
    draggedEntryIdRef.current = entryId;
    pointerTargetEntryIdRef.current = entryId;
    event.currentTarget.setPointerCapture(event.pointerId);
    event.currentTarget.closest(".today-entry")?.classList.add("today-entry--dragging");
  };

  const movePointerDrag = (event: React.PointerEvent<HTMLButtonElement>) => {
    if (!draggedEntryIdRef.current) return;
    event.preventDefault();
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>(".today-entry");
    const targetEntryId = target?.dataset.entryId ?? null;
    document.querySelectorAll(".today-entry--drop-target")
      .forEach((item) => item.classList.remove("today-entry--drop-target"));
    if (target && targetEntryId && targetEntryId !== draggedEntryIdRef.current) {
      target.classList.add("today-entry--drop-target");
      pointerTargetEntryIdRef.current = targetEntryId;
    } else {
      pointerTargetEntryIdRef.current = draggedEntryIdRef.current;
    }
  };

  const finishPointerDrag = (event: React.PointerEvent<HTMLButtonElement>) => {
    const targetEntryId = pointerTargetEntryIdRef.current;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    if (targetEntryId && targetEntryId !== draggedEntryIdRef.current) {
      void dropEntry(targetEntryId);
    }
    clearPointerDrag();
  };

  const done = async (entry: TodayEntryDto) => {
    if (!snapshot || busyEntry) return;
    setBusyEntry(entry.entryId);
    try { await commitSnapshot(await completeTodayEntry(snapshot.planId, entry.entryId), t("today.markedDone", { title: entry.problemTitle })); }
    catch (cause) { setError(todayErrorMessage(cause)); }
    finally { setBusyEntry(null); }
  };

  const previewBudget = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); setError(null);
    const proposedBudget = Number(budgetDraft);
    if (budgetDraft.trim() === "" || !Number.isInteger(proposedBudget) || proposedBudget < 0) {
      setError(t("today.budgetInvalid"));
      return;
    }
    try { setReplan(await previewTodayReplan(proposedBudget)); }
    catch (cause) { setError(todayErrorMessage(cause)); }
  };

  const applyBudget = async () => {
    if (!replan) return;
    try { await commitSnapshot(await applyTodayReplan(replan), t("today.replanApplied")); }
    catch (cause) { setError(todayErrorMessage(cause)); }
  };

  const acceptSuggestion = async (problemId: string) => {
    if (!suggestions) return;
    setBusyEntry(problemId);
    try { await commitSnapshot(await acceptTodayExtraSuggestion(suggestions, problemId), t("today.suggestionAdded")); }
    catch (cause) { setError(todayErrorMessage(cause)); }
    finally { setBusyEntry(null); }
  };

  useEffect(() => {
    if (!replan) return;
    const dialog = replanDialogRef.current;
    replanApplyRef.current?.focus();
    if (!dialog) return;
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        setReplan(null);
        queueMicrotask(() => replanTriggerRef.current?.focus());
        return;
      }
      if (event.key !== "Tab") return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>(
        'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])',
      )];
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, [replan]);

  return <>
    <PageHeader eyebrow={t("today.dailyExecution")} headingRef={headingRef} title={t("today.pageTitle")} />
    <div className="today-workspace"><div className="today-workspace__main">
    <p aria-atomic="true" aria-live="polite" className="sr-only">{announcement}</p>
    {loading ? <p aria-live="polite">{t("today.loadingPlan")}</p> : null}
    {error ? <p aria-live="assertive" className="error-message">{error}</p> : null}
    {!loading && needsBudget ? <section className="empty-state"><h2>{t("today.setBudget")}</h2><p>{t("today.setBudgetDescription")}</p><form className="today-budget-start" noValidate onSubmit={(event) => { event.preventDefault(); const value = Number(initialBudgetDraft); if (initialBudgetDraft.trim() === "" || !Number.isInteger(value) || value < 0) { setError(t("today.budgetInvalid")); return; } void load(true); }}><label>{t("today.minutes")}<input min="0" onInput={(event) => setInitialBudgetDraft(event.currentTarget.value)} required type="number" value={initialBudgetDraft} /></label><button className="primary-action" type="submit">{t("today.createPlan")}</button></form></section> : null}
    {!loading && !snapshot && !needsBudget ? <section className="empty-state"><h2>{t("today.planUnavailable")}</h2><button className="secondary-action" onClick={() => void load(false)} type="button">{t("today.retry")}</button></section> : null}
    {snapshot ? <>
      <section className="today-toolbar" aria-label={t("today.summaryAria")}>
        <dl><div><dt>{t("today.date")}</dt><dd>{snapshot.localDate}</dd></div><div><dt>{t("today.planned")}</dt><dd>{snapshot.plannedMinutes} 分钟</dd></div><div><dt>{t("today.budget")}</dt><dd>{snapshot.budgetMinutes} 分钟</dd></div><div><dt>{t("today.over")}</dt><dd>{snapshot.overBudgetMinutes} 分钟</dd></div></dl>
        <form noValidate onSubmit={previewBudget}><label>{t("today.override")}<input aria-label={t("today.budgetMinutesAria")} min="0" onInput={(event) => setBudgetDraft(event.currentTarget.value)} required type="number" value={budgetDraft} /></label><button className="secondary-action" ref={replanTriggerRef} type="submit">{t("today.previewReplan")}</button></form>
        <div className="today-budget-visual" aria-label={`已计划 ${snapshot.plannedMinutes} 分钟，预算 ${snapshot.budgetMinutes} 分钟`}><div aria-hidden="true"><span style={{ width: `${snapshot.budgetMinutes ? Math.min(100, snapshot.plannedMinutes / snapshot.budgetMinutes * 100) : 0}%` }} /></div><span>今日时间安排</span><strong>{snapshot.plannedMinutes} / {snapshot.budgetMinutes} 分钟</strong></div>
      </section>
      <div className="today-task-heading"><h2>系统推荐任务</h2><span>根据当前学习状态安排</span></div>
      {snapshot.entries.length === 0 ? <section className="empty-state"><h2>{t("today.noTasks")}</h2><p>{t("today.completeBlocksOnly")}</p></section> :
        <ol className="today-list">{snapshot.entries.map((entry, index) => <li className={`today-entry today-entry--${entry.status}`} data-entry-id={entry.entryId} key={entry.entryId} onKeyDown={(event) => { if (event.altKey && event.key === "ArrowUp") { event.preventDefault(); void move(index, -1); } if (event.altKey && event.key === "ArrowDown") { event.preventDefault(); void move(index, 1); } }} tabIndex={0}>
          <div className="today-entry__order"><button aria-label={t("today.drag", { reason: todayReasonLabel(entry.reason) })} className="today-drag-handle" onPointerCancel={clearPointerDrag} onPointerDown={(event) => startPointerDrag(event, entry.entryId)} onPointerMove={movePointerDrag} onPointerUp={finishPointerDrag} title={t("today.dragTitle")} type="button">⋮⋮</button><button aria-label={t("today.moveUp", { reason: todayReasonLabel(entry.reason) })} disabled={index === 0} onClick={() => void move(index, -1)} type="button">↑</button><button aria-label={t("today.moveDown", { reason: todayReasonLabel(entry.reason) })} disabled={index === snapshot.entries.length - 1} onClick={() => void move(index, 1)} type="button">↓</button></div>
          <div className="today-entry__body"><div><span className="today-lane">{todayLaneLabel(entry.lane)}</span><span className={`today-status today-status--${entry.status}`}>{todayStatusLabel(entry.status)}</span>{entry.origin === "manual" ? <span className="today-origin">{t("today.manual")}</span> : null}</div><button className="today-problem-link" onClick={() => navigate(entry.reviewAttemptId && entry.status === "inProgress" ? `/review/${entry.reviewAttemptId}` : `/problems/id/${entry.problemId}`)} type="button"><strong>{displayProblemTitle("", entry.problemTitle)}</strong><span>{entry.problemRating === null ? t("today.unrated") : t("today.rating", { rating: entry.problemRating })} · {todayReasonLabel(entry.reason)} · {entry.planningCostMinutes} 分钟</span></button></div>
          {todayDoneAllowed(entry) && entry.status !== "completed" ? <button className="primary-action" disabled={busyEntry === entry.entryId || entry.status === "unavailable"} onClick={() => void done(entry)} type="button">{t("today.done")}</button> : null}
        </li>)}</ol>}
      {suggestions && suggestions.suggestions.length > 0 ? <section className="today-suggestions"><h2>额外建议</h2><p>还剩 {suggestions.remainingBudgetMinutes} 分钟。未经确认不会自动加入。</p><ul>{suggestions.suggestions.map((item) => <li key={item.problemId}><span><strong>{displayProblemTitle("", item.problemTitle)}</strong><small>{item.problemRating === null ? "未评级" : `评分 ${item.problemRating}`} · {todayReasonLabel(item.reason)} · {item.planningCostMinutes} 分钟</small></span><button className="secondary-action" disabled={busyEntry === item.problemId} onClick={() => void acceptSuggestion(item.problemId)} type="button">加入今日计划</button></li>)}</ul></section> : null}
    </> : null}
    </div><TodayOverview snapshot={snapshot} navigate={navigate} /></div>
    {replan ? <div className="modal-backdrop"><div aria-describedby="today-replan-description" aria-labelledby="today-replan-title" aria-modal="true" ref={replanDialogRef} role="dialog"><h2 id="today-replan-title">应用这次重新规划</h2><p id="today-replan-description">预算从 {replan.expectedSnapshot.budgetMinutes} 调整为 {replan.proposedBudgetMinutes} 分钟。这是仅限今天的覆盖设置；每周默认值和下周同一天不变。计划任务将变为 {replan.proposedPlannedMinutes} 分钟，共 {replan.entries.length} 项。已完成、进行中和手动任务会受到保护。</p><div className="button-row"><button className="primary-action" onClick={() => void applyBudget()} ref={replanApplyRef} type="button">应用重新规划</button><button className="secondary-action" onClick={() => { setBudgetDraft(String(snapshot?.budgetMinutes ?? Number(initialBudgetDraft))); setReplan(null); queueMicrotask(() => replanTriggerRef.current?.focus()); }} type="button">取消</button></div></div></div> : null}
  </>;
}

function todayDoneAllowed(entry: TodayEntryDto) { return entry.reason === "continueLearning" || entry.reason === "relearn" || entry.reason === "upsolve"; }
function todayLaneLabel(lane: TodayEntryDto["lane"]) { return lane === "carryIn" ? "结转" : lane === "review" ? "复习" : "学习"; }
function todayStatusLabel(status: TodayEntryDto["status"]) { return ({ notStarted: "未开始", inProgress: "进行中", completed: "已完成", unavailable: "不可用" } as const)[status]; }
function todayReasonLabel(reason: TodayEntryDto["reason"]) { return ({ continueReview: "继续复习", continueLearning: "继续学习", dueFirstColdStart: "首次冷启动复习", dueLongTermReview: "长期复习", relearn: "重新学习", upsolve: "补题" } as const)[reason]; }
function todayErrorMessage(cause: unknown) { const code = String(cause); if (code.includes("stale_today")) return t("today.errorStale"); if (code.includes("invalid_today_done")) return t("today.errorDone"); if (code.includes("invalid_today_reorder")) return t("today.errorReorder"); if (code.includes("today_integrity")) return t("today.errorIntegrity"); return t("today.errorUnavailable"); }

function contestBookCoverTitle(title: string) {
  const match = /^(Educational\s+)?Codeforces(?:\s+(Global))?\s+Round\s+(\d+)(?:\s*\(([^)]+)\))?/i.exec(title.trim());
  if (!match) return { series: t("contest.archiveEyebrow"), roundNumber: null, subtitle: null };
  return {
    series: match[1] ? t("contest.educationalSeries") : match[2] ? t("contest.globalSeries") : t("contest.roundSeries"),
    roundNumber: match[3],
    subtitle: match[4] ?? null,
  };
}

function contestPlacementMetadata(placement: ContestLibraryPlacementDto) {
  if (placement.seriesName === null || placement.year === null) {
    return <span className="contest-book__placement" data-placement-id={placement.placementId} key={placement.placementId}>{t("contest.needsRepair")}</span>;
  }
  return (
    <span className="contest-book__placement" data-placement-id={placement.placementId} key={placement.placementId}>
      <span data-taxonomy-field="category">{placement.familyName}</span>
      <span aria-hidden="true">{" \u00b7 "}</span>
      <span data-taxonomy-field="series">{placement.seriesName}</span>
      <span aria-hidden="true">{" \u00b7 "}</span>
      <span data-taxonomy-field="year">{placement.year}</span>
    </span>
  );
}

function ContestBookPrototype({ item, navigate }: { item: ContestShelfItemDto; navigate: Navigate }) {
  const title = item.title;
  const placements = item.placements ?? [];
  const coverTitle = contestBookCoverTitle(title);
  const [assetFailed, setAssetFailed] = useState(false);
  const [factsStatus, setFactsStatus] = useState<ContestDetailDto["factsStatus"] | null>(null);
  const [hasUpsolve, setHasUpsolve] = useState(false);
  useEffect(() => {
    let active = true;
    getContestDetail(item.contestId).then((detail) => {
      if (!active) return;
      setFactsStatus(detail.factsStatus);
      setHasUpsolve(detail.problems.some((problem) => problem.upsolveDecision === "planned"));
    }).catch(() => {
      if (active) { setFactsStatus(null); setHasUpsolve(false); }
    });
    return () => { active = false; };
  }, [item.contestId]);
  const statusBadges = [
    factsStatus === "completed" ? <span aria-label="已完成" className="contest-book__status contest-book__status--completed" key="completed">已完成</span> : null,
    hasUpsolve ? <span aria-label="补题" className="contest-book__status contest-book__status--upsolve" key="upsolve">补题</span> : null,
    item.archived ? <span aria-label="已归档" className="contest-book__status contest-book__status--archived" key="archived">已归档</span> : null,
  ].filter(Boolean);
  return (
    <button
      aria-label={t("contest.open", { title })}
      className={`${assetFailed ? "contest-book" : "contest-book contest-book--asset"}${item.archived ? " contest-book--archived" : ""}${factsStatus === "completed" ? " contest-book--completed" : ""}${hasUpsolve ? " contest-book--upsolve" : ""}`}
      data-contest-id={item.contestId}
      onClick={() => navigate(`/contests/${item.contestId}`)}
      type="button"
    >
      {!assetFailed ? <img aria-hidden="true" className="contest-book__shell" onError={() => setAssetFailed(true)} src={contestBookShell} alt="" /> : null}
      <span aria-hidden="true" className="contest-book__volume" />
      <span aria-hidden="true" className="contest-book__spine" />
      <span className="contest-book__cover">
        <span aria-hidden="true" className="contest-book__outer-edge" />
        <span aria-hidden="true" className="contest-book__frame" />
        <span className="contest-book__content">
          <span className="contest-book__masthead">
            <span className="contest-book__collection">Codeforces</span>
            <span className="contest-book__series">{coverTitle.series}</span>
          </span>
          {coverTitle.roundNumber ? <strong className="contest-book__title">
            <span className="contest-book__round-label">{t("contest.round")}</span>
            <span className="contest-book__round-number">{coverTitle.roundNumber}</span>
          </strong> : <strong className="contest-book__title contest-book__title--fallback">{title}</strong>}
          <span className="contest-book__placements">{placements.length > 0 ? placements.map(contestPlacementMetadata) : t("contest.needsRepair")}</span>
          {statusBadges.length > 0 ? <span aria-label="比赛状态" className="contest-book__statuses">{statusBadges}</span> : null}
          {coverTitle.subtitle ? <span className="contest-book__subtitle">{coverTitle.subtitle}</span> : null}
          <span className="contest-book__footer">
            <span className="contest-book__identity">CF {item.contestId}</span>
            <span aria-hidden="true" className="contest-book__motif">ACM-OS</span>
          </span>
        </span>
      </span>
    </button>
  );
}

const CONTEST_CABINET_TIER_COUNT = 3;
const CONTEST_CABINET_SHELF_FOREGROUNDS = [
  contestCabinetShelfForeground1,
  contestCabinetShelfForeground2,
  contestCabinetShelfForeground3,
] as const;

function ContestDisplayStand() {
  return <>
    <img aria-hidden="true" alt="" className="contest-display-stand contest-display-stand--rear" src={contestDisplayStandBack} />
    <img aria-hidden="true" alt="" className="contest-display-stand contest-display-stand--front" src={contestDisplayStandFront} />
  </>;
}

function ContestCabinetTier({ items, navigate, tier }: { items: ContestShelfItemDto[]; navigate: Navigate; tier: number }) {
  return (
    <section aria-label={t("contest.shelfTier", { tier })} className="contest-cabinet__tier" data-tier={tier}>
      <div className="contest-cabinet__back">
        <div className="contest-shelf-books">
          {items.map((item, index) => <div
            className="contest-book-slot"
            data-logical-column={index + 1}
            key={item.contestId}
          >
            <ContestDisplayStand />
            <ContestBookPrototype item={item} navigate={navigate} />
          </div>)}
        </div>
      </div>
      <div aria-hidden="true" className="contest-shelf">
        <img alt="" className="contest-shelf__foreground" src={CONTEST_CABINET_SHELF_FOREGROUNDS[tier - 1]} />
        <span className="contest-shelf__top" />
        <span className="contest-shelf__front" />
        <span className="contest-shelf__bottom-shadow" />
      </div>
    </section>
  );
}

function ContestCabinet({ items, navigate, totalCount }: { items: ContestShelfItemDto[]; navigate: Navigate; totalCount: number }) {
  const presentationRef = useRef<HTMLElement>(null);
  const [booksPerTier, setBooksPerTier] = useState(1);
  useLayoutEffect(() => {
    const presentation = presentationRef.current;
    const booksArea = presentation?.querySelector<HTMLElement>(".contest-shelf-books");
    if (!booksArea) return;
    const measure = () => {
      const slot = presentation?.querySelector<HTMLElement>(".contest-book-slot");
      if (!slot) return;
      const width = booksArea.getBoundingClientRect().width;
      const slotWidth = slot.getBoundingClientRect().width;
      const gap = Number.parseFloat(window.getComputedStyle(booksArea).columnGap) || 0;
      if (width > 0 && slotWidth > 0) {
        setBooksPerTier(Math.max(1, Math.floor((width + gap) / (slotWidth + gap))));
      }
    };
    measure();
    if (typeof window.ResizeObserver === "undefined") {
      window.addEventListener("resize", measure);
      return () => window.removeEventListener("resize", measure);
    }
    const observer = new window.ResizeObserver(measure);
    observer.observe(booksArea);
    const slot = presentation?.querySelector<HTMLElement>(".contest-book-slot");
    if (slot) observer.observe(slot);
    return () => observer.disconnect();
  }, [items.length === 0]);
  const capacity = CONTEST_CABINET_TIER_COUNT * booksPerTier;
  const cabinets = Array.from({ length: Math.max(1, Math.ceil(items.length / capacity)) }, (_, index) =>
    items.slice(index * capacity, (index + 1) * capacity));
  return (
    <section aria-labelledby="contest-cabinet-title" className="contest-cabinet-prototype" ref={presentationRef}>
      <div className="contest-cabinet-prototype__heading">
        <div>
          <p className="eyebrow">{t("contest.archiveEyebrow")}</p>
          <h2 id="contest-cabinet-title">{t("contest.cabinet")}</h2>
        </div>
        <p>{t("contest.count", { count: totalCount })}</p>
      </div>
      {cabinets.map((cabinetItems, cabinetIndex) => <div aria-label={t("contest.cabinetAria")} className="contest-cabinet contest-cabinet--asset" key={cabinetIndex}>
        <div aria-hidden="true" className="contest-cabinet__shell">
          <img alt="" className="contest-cabinet__shell-piece contest-cabinet__shell-piece--left" src={contestCabinetLeft} />
          <img alt="" className="contest-cabinet__shell-piece contest-cabinet__shell-piece--center" src={contestCabinetCenter} />
          <img alt="" className="contest-cabinet__shell-piece contest-cabinet__shell-piece--right" src={contestCabinetRight} />
        </div>
        <div className="contest-cabinet__overlay">
            <div aria-hidden="true" className="contest-cabinet__cornice"><span /></div>
            <div className="contest-cabinet__body">
              <div aria-hidden="true" className="contest-cabinet__stile contest-cabinet__stile--left" />
              <div className="contest-cabinet__tiers">
                {Array.from({ length: CONTEST_CABINET_TIER_COUNT }, (_, index) => (
                  <ContestCabinetTier items={cabinetItems.slice(index * booksPerTier, (index + 1) * booksPerTier)} key={index} navigate={navigate} tier={index + 1} />
                ))}
                {items.length === 0 ? <p className="contest-cabinet__empty">{t("contest.emptyView")}</p> : null}
              </div>
              <div aria-hidden="true" className="contest-cabinet__stile contest-cabinet__stile--right" />
            </div>
            <div aria-hidden="true" className="contest-cabinet__plinth"><span /></div>
        </div>
      </div>)}
    </section>
  );
}

type TaxonomyDeleteOption = { value: number; label: string };

function TaxonomyDeleteDialog({
  kind,
  title,
  currentLabel,
  currentValue,
  context,
  impact,
  replacementLabel,
  replacementValue,
  replacementOptions,
  replacementRequired,
  busy,
  error,
  onReplacementChange,
  onCancel,
  onConfirm,
}: {
  kind: "category" | "series" | "year";
  title: string;
  currentLabel: string;
  currentValue: string;
  context?: { label: string; value: string };
  impact: ReactNode;
  replacementLabel: string;
  replacementValue: number | null;
  replacementOptions: TaxonomyDeleteOption[];
  replacementRequired: boolean;
  busy: boolean;
  error: string | null;
  onReplacementChange: (value: number | null) => void;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  const dialogRef = useRef<HTMLDivElement>(null);
  const replacementRef = useRef<HTMLSelectElement>(null);
  const cancelRef = useRef<HTMLButtonElement>(null);
  const titleId = `contest-taxonomy-delete-${kind}-title`;
  const descriptionId = `contest-taxonomy-delete-${kind}-description`;
  const riskId = `contest-taxonomy-delete-${kind}-risk`;
  const errorId = `contest-taxonomy-delete-${kind}-error`;

  useEffect(() => {
    (replacementOptions.length > 0 ? replacementRef.current : cancelRef.current)?.focus();
  }, [kind, replacementOptions.length]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        if (!busy) onCancel();
        return;
      }
      if (event.key !== "Tab") return;
      const dialog = dialogRef.current;
      if (!dialog) return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>('select:not([disabled]), button:not([disabled]), [tabindex]:not([tabindex="-1"])')];
      if (!focusable.length) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [busy, onCancel]);

  return <div className="modal-backdrop"><div
    aria-describedby={`${descriptionId} ${riskId}${error ? ` ${errorId}` : ""}`}
    aria-labelledby={titleId}
    aria-modal="true"
    className="contest-taxonomy-delete-dialog"
    ref={dialogRef}
    role="dialog"
  >
    <header className="taxonomy-delete-header"><p className="eyebrow">{t("contest.safeDelete")}</p><h2 id={titleId}>{title}</h2></header>
    <section aria-label={currentLabel} className="taxonomy-delete-current">
      <span>{currentLabel}</span><strong>{currentValue}</strong>
      {context ? <div><span>{context.label}</span><strong>{context.value}</strong></div> : null}
    </section>
    <section className="taxonomy-delete-section" id={descriptionId}>
      <h3>{t("contest.deleteImpact")}</h3><div className="taxonomy-delete-copy">{impact}</div>
    </section>
    <section className="taxonomy-delete-section taxonomy-delete-replacement">
      <h3>{t("contest.replacement")}</h3>
      <label>{replacementLabel}{replacementRequired ? <span className="taxonomy-delete-required">{t("contest.required")}</span> : <span>{t("contest.optional")}</span>}
        <select disabled={busy || replacementOptions.length === 0} onChange={(event) => onReplacementChange(event.currentTarget.value ? Number(event.currentTarget.value) : null)} ref={replacementRef} required={replacementRequired} value={replacementValue ?? ""}>
          <option value="">{replacementRequired ? t("contest.chooseReplacement") : t("contest.noReplacement")}</option>
          {replacementOptions.map((option) => <option key={option.value} value={option.value}>{option.label}</option>)}
        </select>
      </label>
      {replacementOptions.length === 0 ? <p className="taxonomy-delete-blocked">{t("contest.noReplacementCandidates")}</p> : null}
      {replacementRequired && replacementValue === null ? <p className="taxonomy-delete-validation">{t("contest.replacementRequired")}</p> : null}
    </section>
    <section className="taxonomy-delete-risk" id={riskId}><strong>{t("contest.riskTitle")}</strong><p>{t("contest.irreversible")}</p><p>{t("contest.checkReplacement")}</p></section>
    {error ? <p aria-live="assertive" className="error-message taxonomy-delete-error" id={errorId} role="alert">{error}</p> : null}
    <footer className="action-row taxonomy-delete-footer"><button className="secondary-action" disabled={busy} onClick={onCancel} ref={cancelRef} type="button">{t("common.cancel")}</button><button className="danger-action" disabled={busy || (replacementRequired && replacementValue === null)} onClick={onConfirm} type="button">{busy ? t("contest.deleting") : t("contest.confirmDelete")}</button></footer>
  </div></div>;
}

function ContestLibraryPage({ navigate }: { navigate: Navigate }) {
  const [libraryContestId, setLibraryContestId] = useState<number | null>(null);
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [families, setFamilies] = useState<ContestLibraryFamilyDto[] | null>(null);
  const [series, setSeries] = useState<ContestLibrarySeriesDto[]>([]);
  const [years, setYears] = useState<ContestLibraryYearDto[]>([]);
  const [yearEntities, setYearEntities] = useState<ContestLibraryYearDto[]>([]);
  const [items, setItems] = useState<ContestShelfItemDto[] | null>(null);
  const [familyId, setFamilyId] = useState<number | null>(null);
  const [seriesFilter, setSeriesFilter] = useState<ContestLibrarySeriesFilterDto>({ kind: "any" });
  const [yearFilter, setYearFilter] = useState<ContestLibraryYearFilterDto>({ kind: "any" });
  const [archiveFilter, setArchiveFilter] = useState<ContestLibraryArchiveFilterDto>("active");
  const [loading, setLoading] = useState(true);
  const [failed, setFailed] = useState(false);
  const [retryNonce, setRetryNonce] = useState(0);
  const [managementMessage, setManagementMessage] = useState<string | null>(null);
  const [managementBusy, setManagementBusy] = useState(false);
  const [managementMode, setManagementMode] = useState<"category" | "series" | "year" | null>(null);
  const [managedFamilyId, setManagedFamilyId] = useState<number | null>(null);
  const [managedSeriesFamilyId, setManagedSeriesFamilyId] = useState<number | null>(null);
  const [managedSeriesId, setManagedSeriesId] = useState<number | null>(null);
  const [managedSeries, setManagedSeries] = useState<ContestLibrarySeriesDto[]>([]);
  const [managedYearId, setManagedYearId] = useState<number | null>(null);
  const [familyDraft, setFamilyDraft] = useState("");
  const [seriesDraft, setSeriesDraft] = useState("");
  const [editingFamily, setEditingFamily] = useState<number | null>(null);
  const [editingSeries, setEditingSeries] = useState<number | null>(null);
  const [editingYear, setEditingYear] = useState<number | null>(null);
  const [creationMode, setCreationMode] = useState<"category" | "series" | "year" | null>(null);
  const [createFamilyDraft, setCreateFamilyDraft] = useState("");
  const [createSeriesDraft, setCreateSeriesDraft] = useState("");
  const [createSeriesFamilyId, setCreateSeriesFamilyId] = useState<number | null>(null);
  const [createYearDraft, setCreateYearDraft] = useState("");
  const [yearDraft, setYearDraft] = useState("");
  const [deleteFamilyTarget, setDeleteFamilyTarget] = useState<number | null>(null);
  const [deleteSeriesTarget, setDeleteSeriesTarget] = useState<number | null>(null);
  const [deleteFamilyReplacement, setDeleteFamilyReplacement] = useState<number | null>(null);
  const [deleteSeriesReplacement, setDeleteSeriesReplacement] = useState<number | null>(null);
  const [deleteYearTarget, setDeleteYearTarget] = useState<number | null>(null);
  const [deleteYearReplacement, setDeleteYearReplacement] = useState<number | null>(null);
  const [deleteFamilySeriesCount, setDeleteFamilySeriesCount] = useState(0);
  const [deleteReplacementRequired, setDeleteReplacementRequired] = useState(false);
  const familyRequest = useRef(0);
  const libraryRequest = useRef(0);
  const managementSeriesRequest = useRef(0);
  const creationPendingRef = useRef(false);
  const managementPendingRef = useRef(false);
  const deletePendingRef = useRef(false);
  const managementSubviewReturnRef = useRef(false);
  const creationDialogRef = useRef<HTMLDivElement>(null);
  const managementDialogRef = useRef<HTMLDivElement>(null);
  const categoryCreateTriggerRef = useRef<HTMLButtonElement>(null);
  const seriesCreateTriggerRef = useRef<HTMLButtonElement>(null);
  const yearCreateTriggerRef = useRef<HTMLButtonElement>(null);
  const categoryManageTriggerRef = useRef<HTMLButtonElement>(null);
  const seriesManageTriggerRef = useRef<HTMLButtonElement>(null);
  const yearManageTriggerRef = useRef<HTMLButtonElement>(null);
  const managementInitialRef = useRef<HTMLButtonElement | HTMLSelectElement>(null);
  const managementRenameActionRef = useRef<HTMLButtonElement>(null);
  const managementRenameInputRef = useRef<HTMLInputElement>(null);
  const categoryCreateInputRef = useRef<HTMLInputElement>(null);
  const seriesCreateFamilyRef = useRef<HTMLSelectElement>(null);
  const yearCreateInputRef = useRef<HTMLInputElement>(null);
  const [contestUrl, setContestUrl] = useState("");
  const [importing, setImporting] = useState(false);
  const [importMessage, setImportMessage] = useState<string | null>(null);
  const [manualContestId, setManualContestId] = useState("");
  const [manualTitle, setManualTitle] = useState("");
  const [manualDate, setManualDate] = useState("");
  const [manualProblems, setManualProblems] = useState([{ index: "A", title: "", sourceUrl: "", statementText: "" }]);

  const validYears = (value: unknown): ContestLibraryYearDto[] => Array.isArray(value)
    ? value.filter((item): item is ContestLibraryYearDto => typeof item === "object" && item !== null && typeof (item as ContestLibraryYearDto).yearId === "number" && typeof (item as ContestLibraryYearDto).value === "number")
    : [];

  const reconcileYearFilter = (filter: ContestLibraryYearFilterDto, available: ContestLibraryYearDto[], entities = yearEntities): ContestLibraryYearFilterDto => {
    if (filter.kind === "any") return filter;
    return [...entities, ...available].some((year) => year.yearId === filter.yearId) ? filter : { kind: "any" };
  };
  const restoreCreationFocus = useCallback((mode: "category" | "series" | "year") => {
    const trigger = mode === "category" ? categoryCreateTriggerRef : mode === "series" ? seriesCreateTriggerRef : yearCreateTriggerRef;
    queueMicrotask(() => trigger.current?.focus());
  }, []);
  const closeCreationDialog = useCallback(() => {
    if (creationPendingRef.current || creationMode === null) return;
    const mode = creationMode;
    setCreationMode(null);
    restoreCreationFocus(mode);
  }, [creationMode, restoreCreationFocus]);
  const openCreationDialog = (mode: "category" | "series" | "year") => {
    setManagementMessage(null);
    if (mode === "category") setCreateFamilyDraft("");
    if (mode === "series") { setCreateSeriesDraft(""); setCreateSeriesFamilyId(familyId); }
    if (mode === "year") setCreateYearDraft("");
    setCreationMode(mode);
  };
  useEffect(() => {
    if (creationMode === null) return;
    const initialFocus = creationMode === "category" ? categoryCreateInputRef.current : creationMode === "series" ? seriesCreateFamilyRef.current : yearCreateInputRef.current;
    initialFocus?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") { if (!creationPendingRef.current) { event.preventDefault(); closeCreationDialog(); } return; }
      if (event.key !== "Tab") return;
      const dialog = creationDialogRef.current;
      if (!dialog) return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>('input:not([disabled]), select:not([disabled]), button:not([disabled]), [tabindex]:not([tabindex="-1"])')];
      if (!focusable.length) return;
      const first = focusable[0]; const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [creationMode, closeCreationDialog]);
  const restoreManagementFocus = useCallback((mode: "category" | "series" | "year") => {
    const trigger = mode === "category" ? categoryManageTriggerRef : mode === "series" ? seriesManageTriggerRef : yearManageTriggerRef;
    queueMicrotask(() => trigger.current?.focus());
  }, []);
  const closeManagementDialog = useCallback(() => {
    if (managementPendingRef.current || managementMode === null) return;
    const mode = managementMode;
    managementSeriesRequest.current += 1;
    setManagementMode(null); setEditingFamily(null); setEditingSeries(null); setEditingYear(null); setManagementMessage(null);
    restoreManagementFocus(mode);
  }, [managementMode, restoreManagementFocus]);
  const loadManagedSeries = async (nextFamilyId: number) => {
    const request = ++managementSeriesRequest.current;
    try {
      const next = await listContestLibrarySeries(nextFamilyId);
      if (request === managementSeriesRequest.current) setManagedSeries(next);
      return next;
    } catch (error) {
      if (request === managementSeriesRequest.current) setManagementMessage(contestLibraryErrorMessage(error));
      return null;
    }
  };
  const openManagementDialog = (mode: "category" | "series" | "year") => {
    setManagementMessage(null); setEditingFamily(null); setEditingSeries(null); setEditingYear(null);
    managementSubviewReturnRef.current = false;
    if (mode === "category") setManagedFamilyId(familyId !== null && families?.some((item) => item.familyId === familyId) ? familyId : null);
    if (mode === "year") setManagedYearId(yearFilter.kind === "exact" && yearEntities.some((item) => item.yearId === yearFilter.yearId) ? yearFilter.yearId : null);
    if (mode === "series") {
      managementSeriesRequest.current += 1;
      setManagedSeriesFamilyId(familyId); setManagedSeries(familyId === null ? [] : series);
      setManagedSeriesId(familyId !== null && seriesFilter.kind === "exact" && series.some((item) => item.seriesId === seriesFilter.seriesId) ? seriesFilter.seriesId : null);
    }
    setManagementMode(mode);
  };
  const cancelRenameSubview = useCallback(() => {
    if (managementPendingRef.current) return;
    managementSubviewReturnRef.current = true;
    setEditingFamily(null); setEditingSeries(null); setEditingYear(null); setManagementMessage(null);
  }, []);
  useEffect(() => {
    if (managementMode === null) return;
    const editing = editingFamily !== null || editingSeries !== null || editingYear !== null;
    if (editing) managementRenameInputRef.current?.focus();
    else if (managementSubviewReturnRef.current) { managementSubviewReturnRef.current = false; managementRenameActionRef.current?.focus(); }
    else (managementInitialRef.current ?? managementDialogRef.current)?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        if (!managementPendingRef.current) { event.preventDefault(); if (editing) cancelRenameSubview(); else closeManagementDialog(); }
        return;
      }
      if (event.key !== "Tab") return;
      const dialog = managementDialogRef.current;
      if (!dialog) return;
      const focusable = [...dialog.querySelectorAll<HTMLElement>('input:not([disabled]), select:not([disabled]), button:not([disabled]), [tabindex]:not([tabindex="-1"])')];
      if (!focusable.length) return;
      const first = focusable[0]; const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [managementMode, editingFamily, editingSeries, editingYear, cancelRenameSubview, closeManagementDialog]);
  const reloadArchive = async (
    nextFamilyId: number | null,
    nextSeriesFilter: ContestLibrarySeriesFilterDto,
    nextYearFilter: ContestLibraryYearFilterDto,
  ) => {
    const request = ++libraryRequest.current;
    setLoading(true); setFailed(false);
    const scope: ContestLibraryScopeDto = nextFamilyId === null
      ? { kind: "all" }
      : { kind: "family", familyId: nextFamilyId, series: nextSeriesFilter, year: nextYearFilter };
    try {
      const nextItems = await listContestLibraryContests({ scope, archive: archiveFilter });
      if (request === libraryRequest.current) { setItems(nextItems); setLoading(false); }
    } catch {
      if (request === libraryRequest.current) { setFailed(true); setLoading(false); }
    }
  };

  useEffect(() => {
    let active = true;
    listContestLibraryFamilies().then((next) => { if (active) setFamilies(next); }).catch(() => { if (active) setFailed(true); });
    listContestLibraryYearEntities().then((next) => { if (active) setYearEntities(validYears(next)); }).catch(() => { if (active) setYearEntities([]); });
    return () => { active = false; };
  }, [retryNonce]);

  useEffect(() => {
    const request = ++familyRequest.current;
    if (familyId === null) { setSeries([]); setYears([]); return; }
    Promise.all([listContestLibrarySeries(familyId), listContestLibraryYears(familyId, seriesFilter)])
      .then(([nextSeries, nextYears]) => {
        if (request !== familyRequest.current) return;
        setSeries(nextSeries); setYears(validYears(nextYears));
      })
      .catch(() => { if (request === familyRequest.current) setManagementMessage(t("contest.familyLoadError")); });
  }, [familyId, seriesFilter]);

  useEffect(() => {
    const request = ++libraryRequest.current;
    const scope: ContestLibraryScopeDto = familyId === null
      ? { kind: "all" }
      : { kind: "family", familyId, series: seriesFilter, year: yearFilter };
    setLoading(true); setFailed(false);
    listContestLibraryContests({ scope, archive: archiveFilter }).then((next) => {
      if (request === libraryRequest.current) { setItems(next); setLoading(false); }
    }).catch(() => { if (request === libraryRequest.current) { setFailed(true); setLoading(false); } });
  }, [familyId, seriesFilter, yearFilter, archiveFilter, retryNonce]);

  const selectFamily = (next: number | null) => {
    setFamilyId(next); setSeries([]); setYears([]); setSeriesFilter({ kind: "any" }); setYearFilter({ kind: "any" });
  };
  const selectSeries = (next: ContestLibrarySeriesFilterDto) => {
    setSeriesFilter(next); setYears([]); setYearFilter({ kind: "any" });
  };
  const refreshFamilies = async (selected: number | null = familyId) => {
    const next = await listContestLibraryFamilies();
    setFamilies(next);
    if (selected !== null && next.some((family) => family.familyId === selected)) setFamilyId(selected);
  };
  const createFamily = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (creationPendingRef.current) return;
    creationPendingRef.current = true; setManagementBusy(true); setManagementMessage(null);
    try { const created = await createContestLibraryFamily(createFamilyDraft); await refreshFamilies(created.familyId); setCreateFamilyDraft(""); setCreationMode(null); restoreCreationFocus("category"); }
    catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { creationPendingRef.current = false; setManagementBusy(false); }
  };
  const renameFamily = async (event: FormEvent<HTMLFormElement>, id: number) => {
    event.preventDefault(); if (managementPendingRef.current) return;
    managementPendingRef.current = true; setManagementBusy(true); setManagementMessage(null);
    try {
      await renameContestLibraryFamily(id, familyDraft);
      await refreshFamilies(familyId); setFamilyDraft(""); managementSubviewReturnRef.current = true; setEditingFamily(null);
    }
    catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { managementPendingRef.current = false; setManagementBusy(false); }
  };
  const createSeries = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (creationPendingRef.current || createSeriesFamilyId === null) return;
    creationPendingRef.current = true; setManagementBusy(true); setManagementMessage(null);
    try {
      await createContestLibrarySeries(createSeriesFamilyId, createSeriesDraft);
      setCreateSeriesDraft("");
      if (familyId === createSeriesFamilyId) setSeries(await listContestLibrarySeries(createSeriesFamilyId));
      setCreationMode(null); restoreCreationFocus("series");
    }
    catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { creationPendingRef.current = false; setManagementBusy(false); }
  };
  const createYear = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (creationPendingRef.current) return;
    creationPendingRef.current = true; setManagementBusy(true); setManagementMessage(null);
    try {
      const value = Number(createYearDraft);
      let created = yearEntities.find((year) => year.value === value);
      if (!created) {
        try { created = await createContestLibraryYear(value); }
        catch (error) {
          if (!String(error).includes("duplicate_year_value")) throw error;
          const available = validYears(await listContestLibraryYearEntities());
          setYearEntities(available);
          created = available.find((year) => year.value === value);
          if (!created) throw error;
        }
      }
      const selected = created;
      setYearEntities((current) => [...current.filter((year) => year.yearId !== selected.yearId), selected].sort((a, b) => b.value - a.value));
      setCreateYearDraft(""); setCreationMode(null); setYearFilter({ kind: "exact", yearId: selected.yearId }); restoreCreationFocus("year");
    }
    catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { creationPendingRef.current = false; setManagementBusy(false); }
  };
  const renameSeries = async (event: FormEvent<HTMLFormElement>, id: number) => {
    event.preventDefault(); if (managementPendingRef.current || managedSeriesFamilyId === null) return;
    managementPendingRef.current = true; setManagementBusy(true); setManagementMessage(null);
    try {
      await renameContestLibrarySeries(id, seriesDraft);
      const next = await loadManagedSeries(managedSeriesFamilyId);
      if (next === null) return;
      if (familyId === managedSeriesFamilyId) setSeries(next);
      setSeriesDraft(""); managementSubviewReturnRef.current = true; setEditingSeries(null);
    }
    catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { managementPendingRef.current = false; setManagementBusy(false); }
  };
  const renameYear = async (event: FormEvent<HTMLFormElement>, id: number) => {
    event.preventDefault(); if (managementPendingRef.current) return;
    managementPendingRef.current = true; setManagementBusy(true); setManagementMessage(null);
    try {
      await renameContestLibraryYear(id, Number(yearDraft));
      const nextYears = await listContestLibraryYearEntities();
      setYearEntities(nextYears); setYearDraft(""); managementSubviewReturnRef.current = true; setEditingYear(null);
      if (familyId !== null) {
        const available = await listContestLibraryYears(familyId, seriesFilter);
        setYears(available); setYearFilter(reconcileYearFilter(yearFilter, available, nextYears));
      }
    }
    catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { managementPendingRef.current = false; setManagementBusy(false); }
  };
  const openFamilyDelete = async (id: number) => {
    if (managementBusy) return;
    setManagementBusy(true); setManagementMessage(null);
    try {
      const ownedSeries = await listContestLibrarySeries(id);
      setDeleteFamilySeriesCount(ownedSeries.length); setDeleteFamilyReplacement(null); setDeleteReplacementRequired(false); setManagementMode(null); setDeleteFamilyTarget(id);
    } catch (error) { setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { setManagementBusy(false); }
  };
  const deleteYear = async (id: number, replacementYearId: number | null) => {
    if (deletePendingRef.current) return;
    deletePendingRef.current = true;
    setManagementBusy(true); setManagementMessage(null);
    try {
      await deleteContestLibraryYear(id, replacementYearId);
      const nextEntities = await listContestLibraryYearEntities();
      setYearEntities(nextEntities); setDeleteYearTarget(null); restoreManagementFocus("year");
      if (familyId !== null) {
        const available = await listContestLibraryYears(familyId, seriesFilter);
        const nextFilter = yearFilter.kind === "exact" && yearFilter.yearId === id
          ? (replacementYearId !== null && nextEntities.some((year) => year.yearId === replacementYearId)
            ? { kind: "exact", yearId: replacementYearId } as const
            : { kind: "any" } as const)
          : reconcileYearFilter(yearFilter, available, nextEntities);
        setYears(available); setYearFilter(nextFilter);
        await reloadArchive(familyId, seriesFilter, nextFilter);
      } else {
        const nextFilter = yearFilter.kind === "exact" && yearFilter.yearId === id
          ? (replacementYearId !== null && nextEntities.some((year) => year.yearId === replacementYearId)
            ? { kind: "exact", yearId: replacementYearId } as const
            : { kind: "any" } as const)
          : reconcileYearFilter(yearFilter, nextEntities, nextEntities);
        setYearFilter(nextFilter);
        await reloadArchive(familyId, seriesFilter, nextFilter);
      }
    }
    catch (error) { if (replacementYearId === null && String(error).includes("year_in_use")) setDeleteReplacementRequired(true); setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { deletePendingRef.current = false; setManagementBusy(false); }
  };
  const deleteFamily = async (id: number, replacementFamilyId: number | null) => {
    if (deletePendingRef.current) return;
    deletePendingRef.current = true;
    setManagementBusy(true); setManagementMessage(null);
    try {
      await deleteContestLibraryFamily(id, replacementFamilyId);
      const nextFamilies = await listContestLibraryFamilies();
      const nextFamilyId = familyId === id
        ? (replacementFamilyId !== null && nextFamilies.some((family) => family.familyId === replacementFamilyId) ? replacementFamilyId : null)
        : familyId;
      let nextSeries: ContestLibrarySeriesDto[] = [];
      let nextSeriesFilter = seriesFilter;
      let nextYears: ContestLibraryYearDto[] = [];
      let nextYearFilter = yearFilter;
      if (nextFamilyId !== null) {
        nextSeries = await listContestLibrarySeries(nextFamilyId);
        const exactSeriesId = nextSeriesFilter.kind === "exact" ? nextSeriesFilter.seriesId : null;
        if (exactSeriesId !== null && !nextSeries.some((item) => item.seriesId === exactSeriesId)) nextSeriesFilter = { kind: "any" };
        nextYears = await listContestLibraryYears(nextFamilyId, nextSeriesFilter);
        nextYearFilter = reconcileYearFilter(nextYearFilter, nextYears);
      } else {
        nextSeriesFilter = { kind: "any" }; nextYearFilter = { kind: "any" };
      }
      setDeleteFamilyTarget(null); restoreManagementFocus("category"); setFamilies(nextFamilies); setFamilyId(nextFamilyId); setSeries(nextSeries); setYears(nextYears);
      setSeriesFilter(nextSeriesFilter); setYearFilter(nextYearFilter);
      await reloadArchive(nextFamilyId, nextSeriesFilter, nextYearFilter);
    }
    catch (error) {
      const code = String(error);
      if (replacementFamilyId === null && code.includes("family_in_use")) setDeleteReplacementRequired(true);
      setManagementMessage(replacementFamilyId !== null && code.includes("family_in_use")
        ? "替代分类中存在同名系列，无法安全迁移。请选择其他替代分类。"
        : contestLibraryErrorMessage(error));
    }
    finally { deletePendingRef.current = false; setManagementBusy(false); }
  };
  const deleteSeries = async (id: number, replacementSeriesId: number | null) => {
    if (deletePendingRef.current) return;
    deletePendingRef.current = true;
    setManagementBusy(true); setManagementMessage(null);
    try {
      await deleteContestLibrarySeries(id, replacementSeriesId);
      if (familyId !== null) {
        const nextSeries = await listContestLibrarySeries(familyId);
        let nextSeriesFilter = seriesFilter;
        if (nextSeriesFilter.kind === "exact" && nextSeriesFilter.seriesId === id) {
          nextSeriesFilter = replacementSeriesId !== null && nextSeries.some((item) => item.seriesId === replacementSeriesId)
            ? { kind: "exact", seriesId: replacementSeriesId }
            : { kind: "any" };
        }
        const exactSeriesId = nextSeriesFilter.kind === "exact" ? nextSeriesFilter.seriesId : null;
        if (exactSeriesId !== null && !nextSeries.some((item) => item.seriesId === exactSeriesId)) nextSeriesFilter = { kind: "any" };
        const nextYears = await listContestLibraryYears(familyId, nextSeriesFilter);
        const nextYearFilter = reconcileYearFilter(yearFilter, nextYears);
        setDeleteSeriesTarget(null); restoreManagementFocus("series"); setSeries(nextSeries); setYears(nextYears); setSeriesFilter(nextSeriesFilter); setYearFilter(nextYearFilter);
        await reloadArchive(familyId, nextSeriesFilter, nextYearFilter);
      } else {
        setDeleteSeriesTarget(null); restoreManagementFocus("series"); await reloadArchive(familyId, seriesFilter, yearFilter);
      }
    }
    catch (error) { if (replacementSeriesId === null && String(error).includes("series_in_use")) setDeleteReplacementRequired(true); setManagementMessage(contestLibraryErrorMessage(error)); }
    finally { deletePendingRef.current = false; setManagementBusy(false); }
  };
  const submitImport = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (importing) return;
    setImporting(true); setImportMessage(null);
    try { const result = await importCodeforcesContest(contestUrl); setLibraryContestId(result.contestId); setImportMessage(result.importStatus === "complete" ? t("contest.imported") : t("contest.snapshotsRemain", { count: result.missingSnapshotProblems.length })); setRetryNonce((value) => value + 1); }
    catch (error) { setImportMessage(contestImportErrorMessage(error)); }
    finally { setImporting(false); }
  };
  const retryMissing = async (contestId: number) => {
    if (importing) return;
    setImporting(true); setImportMessage(null);
    try {
      const result = await importCodeforcesContest(`https://codeforces.com/contest/${contestId}`); setLibraryContestId(result.contestId);
      setImportMessage(result.importStatus === "complete" ? t("contest.snapshotsCompleted") : t("contest.retryRemain", { count: result.missingSnapshotProblems.length }));
      setRetryNonce((value) => value + 1);
    } catch (error) { setImportMessage(contestImportErrorMessage(error)); }
    finally { setImporting(false); }
  };
  const submitManual = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (importing) return;
    setImporting(true); setImportMessage(null);
    try {
      const contestId = Number(manualContestId);
      await importManualCodeforcesContest({ contestId, title: manualTitle, sourceUrl: `https://codeforces.com/contest/${contestId}`, startsAtUtc: manualDate ? `${manualDate}T00:00:00Z` : null, problems: manualProblems });
      setManualContestId("");
      setManualTitle("");
      setManualDate("");
      setManualProblems([{ index: "A", title: "", sourceUrl: "", statementText: "" }]);
      setLibraryContestId(contestId);
      setImportMessage(t("contest.manualSaved"));
      setRetryNonce((value) => value + 1);
    } catch (error) {
      const code = String(error);
      setImportMessage(code.includes("manual_manifest_conflict") ? t("contest.manualConflict") : t("contest.manualError"));
    } finally { setImporting(false); }
  };
  const updateManualProblem = (position: number, patch: Partial<(typeof manualProblems)[number]>) => setManualProblems((current) => current.map((item, index) => index === position ? { ...item, ...patch } : item));
  const managedFamily = families?.find((item) => item.familyId === managedFamilyId) ?? null;
  const managedSeriesItem = managedSeries.find((item) => item.seriesId === managedSeriesId) ?? null;
  const managedYear = yearEntities.find((item) => item.yearId === managedYearId) ?? null;
  const managementIsRenaming = editingFamily !== null || editingSeries !== null || editingYear !== null;
  const managementHasSelection = managementMode === "category" ? managedFamily !== null : managementMode === "series" ? managedSeriesItem !== null : managedYear !== null;
  const startRenameSubview = () => {
    setManagementMessage(null); managementSubviewReturnRef.current = false;
    if (managementMode === "category" && managedFamily) { setEditingFamily(managedFamily.familyId); setFamilyDraft(managedFamily.displayName); }
    if (managementMode === "series" && managedSeriesItem) { setEditingSeries(managedSeriesItem.seriesId); setSeriesDraft(managedSeriesItem.displayName); }
    if (managementMode === "year" && managedYear) { setEditingYear(managedYear.yearId); setYearDraft(String(managedYear.value)); }
  };
  const openManagedDelete = () => {
    if (managementMode === "category" && managedFamily) { void openFamilyDelete(managedFamily.familyId); }
    if (managementMode === "series" && managedSeriesItem) { setDeleteSeriesReplacement(null); setDeleteReplacementRequired(false); setManagementMessage(null); setManagementMode(null); setDeleteSeriesTarget(managedSeriesItem.seriesId); }
    if (managementMode === "year" && managedYear) { setDeleteYearReplacement(null); setDeleteReplacementRequired(false); setManagementMessage(null); setManagementMode(null); setDeleteYearTarget(managedYear.yearId); }
  };
  const cancelDelete = useCallback((mode: "category" | "series" | "year") => {
    if (deletePendingRef.current) return;
    setDeleteFamilyTarget(null); setDeleteSeriesTarget(null); setDeleteYearTarget(null);
    setDeleteReplacementRequired(false); setManagementMessage(null); setManagementMode(mode);
  }, []);
  const deleteFamilyItem = families?.find((item) => item.familyId === deleteFamilyTarget) ?? null;
  const deleteSeriesItem = managedSeries.find((item) => item.seriesId === deleteSeriesTarget) ?? null;
  const deleteSeriesFamily = families?.find((item) => item.familyId === managedSeriesFamilyId) ?? null;
  const deleteYearItem = yearEntities.find((item) => item.yearId === deleteYearTarget) ?? null;
  const availableYears = [...yearEntities, ...years.filter((year) => !yearEntities.some((item) => item.yearId === year.yearId))].sort((a, b) => b.value - a.value);
  const visibleItems = items && familyId === null && yearFilter.kind === "exact"
    ? items.filter((item) => item.placements?.some((placement) => placement.yearId === yearFilter.yearId))
    : items;
  const deleteDialogOpen = deleteFamilyTarget !== null || deleteSeriesTarget !== null || deleteYearTarget !== null;

  return (
    <>
      <PageHeader eyebrow={t("contest.library")} headingRef={headingRef} title="比赛" />
      {libraryContestId !== null ? <ProblemLibrarySelection key={libraryContestId} contestId={libraryContestId} onClose={() => setLibraryContestId(null)} /> : null}
      <section className="content-panel contest-library-navigation" aria-label={t("contest.libraryNav")}>
        <div className="contest-library-navigation__header"><div><p className="eyebrow">{t("contest.browse")}</p><h2>{t("contest.archiveEyebrow")}</h2></div><label>{t("contest.archiveStatus")}<select value={archiveFilter} onChange={(event) => setArchiveFilter(event.currentTarget.value as ContestLibraryArchiveFilterDto)}><option value="active">{t("contest.activeContests")}</option><option value="archived">{t("contest.archivedContests")}</option><option value="all">{t("contest.allContests")}</option></select></label></div>
        <div className="contest-library-navigation__levels">
          <div className="taxonomy-filter-group">
            <div className="taxonomy-filter-group__header"><span className="filter-label">{t("contest.family")}</span><button aria-label={t("contest.manageFamily")} className="text-button taxonomy-manage-trigger" onClick={() => openManagementDialog("category")} ref={categoryManageTriggerRef} type="button">{t("contest.edit")}</button></div>
            <div className="filter-options"><button className={familyId === null ? "filter-option filter-option--selected" : "filter-option"} onClick={() => selectFamily(null)} type="button">{t("contest.allContests")}</button>{families?.map((family) => <button className={familyId === family.familyId ? "filter-option filter-option--selected" : "filter-option"} key={family.familyId} onClick={() => selectFamily(family.familyId)} type="button">{family.displayName}</button>)}<button aria-label={t("contest.createFamily")} className="filter-option filter-option--create" onClick={() => openCreationDialog("category")} ref={categoryCreateTriggerRef} type="button"><span aria-hidden="true">+</span></button></div>
          </div>
          <div className="taxonomy-filter-group">
            <div className="taxonomy-filter-group__header"><span className="filter-label">{t("contest.series")}</span><button aria-label={t("contest.manageSeries")} className="text-button taxonomy-manage-trigger" onClick={() => openManagementDialog("series")} ref={seriesManageTriggerRef} type="button">{t("contest.edit")}</button></div>
            <div className="filter-options"><button className={seriesFilter.kind === "any" ? "filter-option filter-option--selected" : "filter-option"} onClick={() => selectSeries({ kind: "any" })} type="button">{t("contest.allSeries")}</button>{series.map((item) => <button className={seriesFilter.kind === "exact" && seriesFilter.seriesId === item.seriesId ? "filter-option filter-option--selected" : "filter-option"} key={item.seriesId} onClick={() => selectSeries({ kind: "exact", seriesId: item.seriesId })} type="button">{item.displayName}</button>)}<button aria-label={t("contest.createSeries")} className="filter-option filter-option--create" onClick={() => openCreationDialog("series")} ref={seriesCreateTriggerRef} type="button"><span aria-hidden="true">+</span></button></div>
          </div>
          <div className="taxonomy-filter-group">
            <div className="taxonomy-filter-group__header"><span className="filter-label">{t("contest.year")}</span><button aria-label={t("contest.manageYear")} className="text-button taxonomy-manage-trigger" onClick={() => openManagementDialog("year")} ref={yearManageTriggerRef} type="button">{t("contest.edit")}</button></div>
            <div className="filter-options"><button className={yearFilter.kind === "any" ? "filter-option filter-option--selected" : "filter-option"} onClick={() => setYearFilter({ kind: "any" })} type="button">全部年份</button>{availableYears.map((year) => <button className={yearFilter.kind === "exact" && yearFilter.yearId === year.yearId ? "filter-option filter-option--selected" : "filter-option"} key={year.yearId} onClick={() => setYearFilter({ kind: "exact", yearId: year.yearId })} type="button">{year.value}</button>)}<button aria-label={t("contest.createYear")} className="filter-option filter-option--create" onClick={() => openCreationDialog("year")} ref={yearCreateTriggerRef} type="button"><span aria-hidden="true">+</span></button></div>
          </div>
        </div>
        {families === null && !failed ? <p aria-busy="true">{t("contest.loading")}</p> : null}
        {managementMessage && !deleteDialogOpen ? <p aria-live="polite" className="error-message">{managementMessage}</p> : null}
        {creationMode ? <div className="modal-backdrop"><div aria-labelledby="contest-taxonomy-create-title" aria-modal="true" className="contest-taxonomy-create-dialog" ref={creationDialogRef} role="dialog"><form className="contest-taxonomy-create-form" onSubmit={creationMode === "category" ? createFamily : creationMode === "series" ? createSeries : createYear}>
          {creationMode === "year" ? <p>年份在所有分类中共用，已有年份可以直接选用。</p> : null}
          <h2 id="contest-taxonomy-create-title">{creationMode === "category" ? t("contest.createFamily") : creationMode === "series" ? t("contest.createSeries") : t("contest.createYear")}</h2>
          {creationMode === "category" ? <label>{t("contest.familyName")}<input disabled={managementBusy} onInput={(event) => setCreateFamilyDraft(event.currentTarget.value)} ref={categoryCreateInputRef} required value={createFamilyDraft} /></label> : creationMode === "series" ? <><label>{t("contest.family")}<select disabled={managementBusy} onChange={(event) => setCreateSeriesFamilyId(event.currentTarget.value ? Number(event.currentTarget.value) : null)} ref={seriesCreateFamilyRef} required value={createSeriesFamilyId ?? ""}><option disabled value="">{t("contest.selectedFamily")}</option>{families?.map((family) => <option key={family.familyId} value={family.familyId}>{family.displayName}</option>)}</select></label><label>{t("contest.seriesName")}<input disabled={managementBusy} onInput={(event) => setCreateSeriesDraft(event.currentTarget.value)} required value={createSeriesDraft} /></label></> : <label>{t("contest.year")}<input disabled={managementBusy} min="1" onInput={(event) => setCreateYearDraft(event.currentTarget.value)} ref={yearCreateInputRef} required type="number" value={createYearDraft} /></label>}
          {managementMessage ? <p aria-live="polite" className="error-message">{managementMessage}</p> : null}
          <div className="action-row contest-taxonomy-create-form__actions"><button className="secondary-action" disabled={managementBusy} onClick={closeCreationDialog} type="button">{t("common.cancel")}</button><button className="primary-action" disabled={managementBusy || (creationMode === "series" && createSeriesFamilyId === null)} type="submit">{managementBusy ? t("contest.saving") : creationMode === "category" ? t("contest.createFamily") : creationMode === "series" ? t("contest.createSeries") : t("contest.createYear")}</button></div>
        </form></div></div> : null}
        {managementMode ? <div className="modal-backdrop"><div aria-labelledby="contest-taxonomy-management-title" aria-modal="true" className="contest-taxonomy-management-dialog" ref={managementDialogRef} role="dialog" tabIndex={-1}>
          {managementIsRenaming ? <form className="contest-taxonomy-management contest-taxonomy-management--rename" onSubmit={(event) => editingFamily !== null ? void renameFamily(event, editingFamily) : editingSeries !== null ? void renameSeries(event, editingSeries) : editingYear !== null ? void renameYear(event, editingYear) : undefined}>
            <h2 id="contest-taxonomy-management-title">{editingFamily !== null ? t("contest.renameFamily") : editingSeries !== null ? t("contest.renameSeries") : t("contest.renameYear")}</h2>
            {editingSeries !== null ? <div className="taxonomy-management-context"><span>{t("contest.family")}</span><strong>{families?.find((item) => item.familyId === managedSeriesFamilyId)?.displayName ?? ""}</strong></div> : null}
            <div className="taxonomy-management-context"><span>{t("contest.currentName")}</span><strong>{editingFamily !== null ? managedFamily?.displayName : editingSeries !== null ? managedSeriesItem?.displayName : managedYear?.value}</strong></div>
            <label>{t("contest.newName")}<input disabled={managementBusy} min={editingYear !== null ? 1 : undefined} onInput={(event) => editingYear !== null ? setYearDraft(event.currentTarget.value) : editingSeries !== null ? setSeriesDraft(event.currentTarget.value) : setFamilyDraft(event.currentTarget.value)} ref={managementRenameInputRef} required type={editingYear !== null ? "number" : "text"} value={editingYear !== null ? yearDraft : editingSeries !== null ? seriesDraft : familyDraft} /></label>
            {managementMessage ? <p aria-live="polite" className="error-message">{managementMessage}</p> : null}
            <div className="action-row taxonomy-management-actions"><button className="secondary-action" disabled={managementBusy} onClick={cancelRenameSubview} type="button">{t("common.cancel")}</button><button className="primary-action" disabled={managementBusy} type="submit">{managementBusy ? t("contest.saving") : t("contest.saveName")}</button></div>
          </form> : <div className="contest-taxonomy-management">
            <h2 id="contest-taxonomy-management-title">{managementMode === "category" ? t("contest.manageFamily") : managementMode === "series" ? t("contest.manageSeries") : t("contest.manageYear")}</h2>
            {managementMode === "series" ? <label>{t("contest.family")}<select disabled={managementBusy} onChange={(event) => { const next = event.currentTarget.value ? Number(event.currentTarget.value) : null; managementSeriesRequest.current += 1; setManagedSeriesFamilyId(next); setManagedSeriesId(null); setManagedSeries([]); setManagementMessage(null); if (next !== null) void loadManagedSeries(next); }} ref={managementInitialRef as React.RefObject<HTMLSelectElement>} value={managedSeriesFamilyId ?? ""}><option value="">{t("contest.chooseFamily")}</option>{families?.map((item) => <option key={item.familyId} value={item.familyId}>{item.displayName}</option>)}</select></label> : null}
            <p className="taxonomy-management-instruction">{managementMode === "category" ? t("contest.chooseManagedFamily") : managementMode === "series" ? t("contest.chooseManagedSeries") : t("contest.chooseManagedYear")}</p>
            {managementMode === "category" ? families && families.length > 0 ? <div className="taxonomy-management-options">{families.map((item, index) => <button aria-pressed={managedFamilyId === item.familyId} className={managedFamilyId === item.familyId ? "taxonomy-management-option taxonomy-management-option--selected" : "taxonomy-management-option"} key={item.familyId} onClick={() => setManagedFamilyId(item.familyId)} ref={index === 0 ? managementInitialRef as React.RefObject<HTMLButtonElement> : undefined} type="button">{item.displayName}</button>)}</div> : <p className="taxonomy-management-empty">{t("contest.noManagedFamilies")}</p> : null}
            {managementMode === "series" ? managedSeriesFamilyId === null ? <p className="taxonomy-management-empty">{t("contest.chooseFamilyFirst")}</p> : managedSeries.length > 0 ? <div className="taxonomy-management-options">{managedSeries.map((item) => <button aria-pressed={managedSeriesId === item.seriesId} className={managedSeriesId === item.seriesId ? "taxonomy-management-option taxonomy-management-option--selected" : "taxonomy-management-option"} key={item.seriesId} onClick={() => setManagedSeriesId(item.seriesId)} type="button">{item.displayName}</button>)}</div> : <p className="taxonomy-management-empty">{t("contest.noManagedSeries")}</p> : null}
            {managementMode === "year" ? yearEntities.length > 0 ? <div className="taxonomy-management-options">{yearEntities.map((item, index) => <button aria-pressed={managedYearId === item.yearId} className={managedYearId === item.yearId ? "taxonomy-management-option taxonomy-management-option--selected" : "taxonomy-management-option"} key={item.yearId} onClick={() => setManagedYearId(item.yearId)} ref={index === 0 ? managementInitialRef as React.RefObject<HTMLButtonElement> : undefined} type="button">{item.value}</button>)}</div> : <p className="taxonomy-management-empty">{t("contest.noManagedYears")}</p> : null}
            <div aria-live="polite" className="taxonomy-management-current"><span>{t("contest.currentSelection")}</span><strong>{managementMode === "category" ? managedFamily?.displayName ?? t("contest.noneSelected") : managementMode === "series" ? managedSeriesItem?.displayName ?? t("contest.noneSelected") : managedYear?.value ?? t("contest.noneSelected")}</strong></div>
            {managementMessage ? <p aria-live="polite" className="error-message">{managementMessage}</p> : null}
            <div className="action-row taxonomy-management-actions"><button className="secondary-action" disabled={managementBusy} onClick={closeManagementDialog} type="button">{t("common.cancel")}</button><button className="text-button" disabled={!managementHasSelection || managementBusy} onClick={startRenameSubview} ref={managementRenameActionRef} type="button">{t("contest.rename")}</button><button className="danger-action" disabled={!managementHasSelection || managementBusy} onClick={openManagedDelete} type="button">{t("common.delete")}</button></div>
          </div>}
        </div></div> : null}
        {deleteFamilyTarget !== null && deleteFamilyItem ? <TaxonomyDeleteDialog busy={managementBusy} currentLabel={t("contest.currentFamily")} currentValue={deleteFamilyItem.displayName} error={managementMessage} impact={<p>{t("contest.deleteFamilyImpact", { count: deleteFamilySeriesCount })}</p>} kind="category" onCancel={() => cancelDelete("category")} onConfirm={() => void deleteFamily(deleteFamilyTarget, deleteFamilyReplacement)} onReplacementChange={(value) => { setDeleteFamilyReplacement(value); setManagementMessage(null); }} replacementLabel={t("contest.replacementFamily")} replacementOptions={(families ?? []).filter((item) => item.familyId !== deleteFamilyTarget).map((item) => ({ value: item.familyId, label: item.displayName }))} replacementRequired={deleteReplacementRequired} replacementValue={deleteFamilyReplacement} title={t("contest.deleteFamilyTitle")} /> : null}
        {deleteSeriesTarget !== null && deleteSeriesItem ? <TaxonomyDeleteDialog busy={managementBusy} context={deleteSeriesFamily ? { label: t("contest.belongsToFamily"), value: deleteSeriesFamily.displayName } : undefined} currentLabel={t("contest.currentSeries")} currentValue={deleteSeriesItem.displayName} error={managementMessage} impact={<p>{t("contest.deleteSeriesImpact")}</p>} kind="series" onCancel={() => cancelDelete("series")} onConfirm={() => void deleteSeries(deleteSeriesTarget, deleteSeriesReplacement)} onReplacementChange={(value) => { setDeleteSeriesReplacement(value); setManagementMessage(null); }} replacementLabel={t("contest.replacementSeries")} replacementOptions={managedSeries.filter((item) => item.seriesId !== deleteSeriesTarget).map((item) => ({ value: item.seriesId, label: item.displayName }))} replacementRequired={deleteReplacementRequired} replacementValue={deleteSeriesReplacement} title={t("contest.deleteSeriesTitle")} /> : null}
        {deleteYearTarget !== null && deleteYearItem ? <TaxonomyDeleteDialog busy={managementBusy} currentLabel={t("contest.currentYear")} currentValue={String(deleteYearItem.value)} error={managementMessage} impact={<p>{t("contest.deleteYearImpact")}</p>} kind="year" onCancel={() => cancelDelete("year")} onConfirm={() => void deleteYear(deleteYearTarget, deleteYearReplacement)} onReplacementChange={(value) => { setDeleteYearReplacement(value); setManagementMessage(null); }} replacementLabel={t("contest.replacementYear")} replacementOptions={yearEntities.filter((item) => item.yearId !== deleteYearTarget).map((item) => ({ value: item.yearId, label: String(item.value) }))} replacementRequired={deleteReplacementRequired} replacementValue={deleteYearReplacement} title={t("contest.deleteYearTitle")} /> : null}
      </section>
      <section aria-labelledby="contest-add-heading" className="content-panel contest-add-panel">
        <header className="contest-add-panel__header"><h2 id="contest-add-heading">{t("contest.addContest")}</h2></header>
        <form className="contest-import-form" onSubmit={submitImport}><label>{t("contest.url")}<input autoComplete="off" disabled={importing} onInput={(event) => { setContestUrl(event.currentTarget.value); setImportMessage(null); }} placeholder="https://codeforces.com/contest/1979" required value={contestUrl} /></label><button className="primary-action" disabled={importing} type="submit">{importing ? t("contest.importing") : t("contest.import")}</button></form>
        {importMessage ? <p aria-live="polite" className="system-caption contest-add-panel__status">{importMessage}</p> : null}
        <details className="manual-import-panel"><summary>{t("contest.manualImport")}</summary><form className="manual-import-form" onSubmit={submitManual}><p>{t("contest.manualDescription")}</p><label>{t("contest.contestId")}<input inputMode="numeric" min="1" onInput={(event) => setManualContestId(event.currentTarget.value)} required type="number" value={manualContestId} /></label><label>{t("contest.contestTitle")}<input onInput={(event) => setManualTitle(event.currentTarget.value)} required value={manualTitle} /></label><label>{t("contest.contestDate")}<input onInput={(event) => setManualDate(event.currentTarget.value)} required type="date" value={manualDate} /></label>{manualProblems.map((problem, position) => <fieldset className="manual-problem-card" key={position}><legend>{t("contest.problemNumber", { count: position + 1 })}</legend><label>{t("contest.problemIndex")}<input aria-label={t("contest.manualIndexAria", { count: position + 1 })} onInput={(event) => updateManualProblem(position, { index: event.currentTarget.value })} required value={problem.index} /></label><label>{t("contest.englishTitle")}<input aria-label={t("contest.manualTitleAria", { count: position + 1 })} onInput={(event) => updateManualProblem(position, { title: event.currentTarget.value })} required value={problem.title} /></label><label>{t("contest.problemUrl")}<input aria-label={t("contest.manualUrlAria", { count: position + 1 })} onInput={(event) => updateManualProblem(position, { sourceUrl: event.currentTarget.value })} required type="url" value={problem.sourceUrl} /></label><label>{t("contest.statementText")}<textarea aria-label={t("contest.manualStatementAria", { count: position + 1 })} onInput={(event) => updateManualProblem(position, { statementText: event.currentTarget.value })} required rows={8} value={problem.statementText} /></label></fieldset>)}<div className="action-row"><button className="secondary-action" onClick={() => setManualProblems((current) => [...current, { index: "", title: "", sourceUrl: "", statementText: "" }])} type="button">{t("contest.addProblem")}</button><button className="primary-action" disabled={importing} type="submit">{t("contest.saveManual")}</button></div></form></details>
      </section>
      {failed ? <section className="empty-state" role="alert"><h2>{t("contest.unavailable")}</h2><p>{t("contest.unavailableDescription")}</p><button className="secondary-action" onClick={() => setRetryNonce((value) => value + 1)} type="button">{t("common.retry")}</button></section> : null}
      {loading && !failed ? <section className="empty-state" aria-busy="true"><p>{t("contest.loading")}</p></section> : null}
      {!loading && !failed && items ? (
        <>
          <ContestCabinet items={visibleItems ?? []} navigate={navigate} totalCount={visibleItems?.length ?? 0} />
          {items.some((item) => !item.archived && item.importStatus === "incomplete") ? (
            <div aria-label={t("contest.retrySnapshots")} className="contest-shelf-maintenance">
              {items.filter((item) => !item.archived && item.importStatus === "incomplete").map((item) => (
                <button className="secondary-action" disabled={importing} key={item.contestId} onClick={() => void retryMissing(item.contestId)} type="button">
                  {t("contest.retrySnapshotsFor", { title: item.title })}
                </button>
              ))}
            </div>
          ) : null}
        </>
      ) : null}
    </>
  );
}

function ContestShelf({ navigate }: { navigate: Navigate }) {
  const [libraryContestId, setLibraryContestId] = useState<number | null>(null);
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [items, setItems] = useState<ContestShelfItemDto[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [contestUrl, setContestUrl] = useState("");
  const [importing, setImporting] = useState(false);
  const [importMessage, setImportMessage] = useState<string | null>(null);
  const [manualContestId, setManualContestId] = useState("");
  const [manualTitle, setManualTitle] = useState("");
  const [manualDate, setManualDate] = useState("");
  const [manualProblems, setManualProblems] = useState([{ index: "A", title: "", sourceUrl: "", statementText: "" }]);
  const [showArchived, setShowArchived] = useState(false);
  useEffect(() => { getContestShelf().then(setItems).catch(() => setFailed(true)); }, []);
  const submitImport = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (importing) return;
    setImporting(true); setImportMessage(null);
    try {
      const result = await importCodeforcesContest(contestUrl); setLibraryContestId(result.contestId);
      setImportMessage(result.importStatus === "complete" ? "比赛已完整导入。" : `比赛已保存，仍有 ${result.missingSnapshotProblems.length} 道题的题面尚未导入。`);
      setItems(await getContestShelf());
    } catch (error) {
      setImportMessage(contestImportErrorMessage(error));
    } finally { setImporting(false); }
  };
  const retryMissing = async (contestId: number) => {
    if (importing) return;
    setImporting(true); setImportMessage(null);
    try {
      const result = await importCodeforcesContest(`https://codeforces.com/contest/${contestId}`); setLibraryContestId(result.contestId);
      setImportMessage(result.importStatus === "complete" ? "缺失题面已补齐，比赛导入完成。" : `重试完成，仍有 ${result.missingSnapshotProblems.length} 道题的题面尚未导入。`);
      setItems(await getContestShelf());
    } catch (error) {
      setImportMessage(contestImportErrorMessage(error));
    } finally { setImporting(false); }
  };
  const submitManual = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (importing) return; setImporting(true); setImportMessage(null);
    try {
      const contestId = Number(manualContestId);
      await importManualCodeforcesContest({ contestId, title: manualTitle, sourceUrl: `https://codeforces.com/contest/${contestId}`, startsAtUtc: manualDate ? `${manualDate}T00:00:00Z` : null, problems: manualProblems });
      setManualContestId("");
      setManualTitle("");
      setManualDate("");
      setManualProblems([{ index: "A", title: "", sourceUrl: "", statementText: "" }]);
      setLibraryContestId(contestId);
      setImportMessage(t("contest.manualSaved"));
      setItems(await getContestShelf());
    } catch (error) { const code = String(error); setImportMessage(code.includes("manual_manifest_conflict") ? t("contest.manualConflict") : t("contest.manualError")); }
    finally { setImporting(false); }
  };
  const updateManualProblem = (position: number, patch: Partial<(typeof manualProblems)[number]>) => setManualProblems((current) => current.map((item, index) => index === position ? { ...item, ...patch } : item));
  return (
    <>
      <PageHeader eyebrow="M1 · 比赛导入" headingRef={headingRef} title="比赛" />
      {libraryContestId !== null ? <ProblemLibrarySelection key={libraryContestId} contestId={libraryContestId} onClose={() => setLibraryContestId(null)} /> : null}
      <form className="content-panel contest-import-form" onSubmit={submitImport}>
        <label>Codeforces 公开比赛网址
          <input autoComplete="off" disabled={importing} onInput={(event) => { setContestUrl(event.currentTarget.value); setImportMessage(null); }} placeholder="https://codeforces.com/contest/1979" required value={contestUrl} />
        </label>
        <button className="primary-action" disabled={importing} type="submit">{importing ? "导入中…" : "导入比赛"}</button>
        {importMessage ? <p aria-live="polite" className="system-caption">{importMessage}</p> : null}
      </form>
      <details className="content-panel manual-import-panel"><summary>手动比赛导入</summary><form className="manual-import-form" onSubmit={submitManual}><p>请填写明确的 Codeforces 比赛 ID 和标准题号。系统不会使用模糊相似度合并题目。</p><label>比赛 ID<input inputMode="numeric" min="1" onInput={(event) => setManualContestId(event.currentTarget.value)} required type="number" value={manualContestId} /></label><label>比赛标题<input onInput={(event) => setManualTitle(event.currentTarget.value)} required value={manualTitle} /></label><label>比赛日期<input onInput={(event) => setManualDate(event.currentTarget.value)} required type="date" value={manualDate} /></label>{manualProblems.map((problem, position) => <fieldset className="manual-problem-card" key={position}><legend>题目 {position + 1}</legend><label>题号<input aria-label={`手动题目 ${position + 1} 题号`} onInput={(event) => updateManualProblem(position, { index: event.currentTarget.value })} required value={problem.index} /></label><label>英文标题<input aria-label={`手动题目 ${position + 1} 标题`} onInput={(event) => updateManualProblem(position, { title: event.currentTarget.value })} required value={problem.title} /></label><label>题目链接<input aria-label={`手动题目 ${position + 1} 链接`} onInput={(event) => updateManualProblem(position, { sourceUrl: event.currentTarget.value })} required type="url" value={problem.sourceUrl} /></label><label>题面正文<textarea aria-label={`手动题目 ${position + 1} 题面`} onInput={(event) => updateManualProblem(position, { statementText: event.currentTarget.value })} required rows={8} value={problem.statementText} /></label></fieldset>)}<div className="action-row"><button className="secondary-action" onClick={() => setManualProblems((current) => [...current, { index: "", title: "", sourceUrl: "", statementText: "" }])} type="button">添加题目</button><button className="primary-action" disabled={importing} type="submit">保存手动比赛</button></div></form></details>
      {failed ? <section className="empty-state" role="alert"><h2>比赛数据暂不可用</h2><p>无法读取本地系统事实，任何导入状态都没有改变。</p></section> : null}
      {items?.length === 0 ? <section className="empty-state"><h2>尚未导入比赛</h2><p>请输入完整的 Codeforces 比赛网址，例如 https://codeforces.com/contest/1979。</p></section> : null}
      {items?.length ? <section className="content-panel" aria-label="已导入比赛"><button className="secondary-action" onClick={() => setShowArchived((current) => !current)} type="button">{showArchived ? "查看进行中的比赛" : "查看已归档比赛"}</button><ul className="detail-list">{items.filter((item) => item.archived === showArchived).map((item) => <li key={item.contestId}><button className="list-link" onClick={() => navigate(`/contests/${item.contestId}`)} type="button"><strong>{item.title}</strong><span>Codeforces {item.contestId} · {item.problemCount} 道题 · {item.archived ? "已归档" : item.importStatus === "complete" ? "导入完整" : `${item.missingSnapshotCount} 道题面缺失`}</span></button>{!item.archived && item.importStatus === "incomplete" ? <button className="secondary-action" disabled={importing} onClick={() => retryMissing(item.contestId)} type="button">重试缺失题面</button> : null}</li>)}</ul></section> : null}
      {items === null && !failed ? <section className="empty-state" aria-busy="true"><p>正在读取本地比赛…</p></section> : null}
    </>
  );
}

function contestImportErrorMessage(error: unknown): string {
  const code = error instanceof Error ? error.message : String(error);
  if (code.includes("unsupported_contest_url")) {
    return "比赛网址格式不正确。请输入完整地址，例如 https://codeforces.com/contest/1979。";
  }
  if (code.includes("invalid_remote_data")) {
    return "Codeforces 返回的比赛数据无法识别，本地已有导入数据保持不变。";
  }
  if (code.includes("adapter_unavailable")) {
    return "Codeforces 导入组件无法启动，请重新启动 ACM-OS 后再试。";
  }
  return "连接或读取 Codeforces 失败，请检查网络后重试；本地已有导入数据保持不变。";
}

function contestLibraryErrorMessage(error: unknown): string {
  const code = String(error);
  const messages: Record<string, string> = {
    invalid_name: "名称不能为空，也不能包含控制字符。",
    duplicate_family_name: "此分类名称已存在。",
    duplicate_series_name: "此分类中已存在同名系列。",
    family_not_found: "所选分类已不存在，请重新加载后再试。",
    series_not_found: "所选系列已不存在，请重新加载后再试。",
    contest_not_found: "比赛已不存在，请返回比赛库并重新加载。",
    placement_not_found: "此归档位置已不存在，请重新加载后再试。",
    series_family_mismatch: "此系列属于其他分类。",
    family_in_use: "分类仍被比赛使用，请选择替代分类后再删除。",
    series_in_use: "系列仍被比赛使用，请选择替代系列或解除关联后再删除。",
    year_not_found: "所选年份已不存在，请重新加载后再试。",
    duplicate_year_value: "此年份已存在。",
    year_in_use: "年份仍被比赛使用，请选择替代年份或解除关联后再删除。",
    duplicate_placement: "此比赛已存在相同的分类、系列、年份和序号位置。",
    invalid_year: "年份必须留空或填写正整数。",
    invalid_ordinal: "序号必须留空或填写正整数。",
    contest_library_persistence_unavailable: "比赛库暂不可用，请在不更改本地数据的情况下重试。",
    contest_library_integrity_violation: "比赛库数据未通过完整性检查，本地数据没有改变。",
  };
  return messages[code] ?? "比赛库操作失败，现有数据没有改变。";
}

function ProblemIndex({ navigate }: { navigate: Navigate }) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [items, setItems] = useState<LightweightProblemItemDto[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [independent, setIndependent] = useState<IndependentProblemDto[] | null>(null);
  const reload = async () => {
    const [nextItems, nextIndependent] = await Promise.all([getLightweightProblems(), getIndependentProblems()]);
    setItems(nextItems); setIndependent(nextIndependent); setFailed(false);
  };
  useEffect(() => { void reload().catch(() => setFailed(true)); }, []);
  return (
    <div className="problem-index-page">
      <PageHeader eyebrow={t("problem.indexEyebrow")} headingRef={headingRef} title="我的题库" />
      <SingleProblemImport onImported={async (id) => { await reload(); navigate(`/problems/id/${id}`); }} />
      {failed ? <section className="empty-state" role="alert"><h2>{t("problem.indexUnavailable")}</h2><p>{t("problem.noStateChanged")}</p></section> : null}
      {items !== null && independent !== null ? <ProblemLibrary navigate={navigate} items={[
        ...items.map((item) => ({ id: `cf-${item.contestId}-${item.index}`, code: `${item.contestId}${item.index}`, title: displayProblemTitle(item.index, item.title), source: "Codeforces", rating: item.rating, importedAtUtc: item.importedAtUtc, statementHtml: item.statementHtml, hasStatementSnapshot: item.hasStatementSnapshot, route: `/problems/${item.contestId}/${item.index}` })),
        ...independent.map((item) => ({ id: item.problemId, code: null, title: displayProblemTitle("", item.title), source: "单题录入", rating: item.rating, importedAtUtc: item.importedAtUtc, statementHtml: item.statementHtml, hasStatementSnapshot: item.hasStatementSnapshot, route: `/problems/id/${item.problemId}` })),
      ]} /> : null}
      {items?.length === 0 && independent?.length === 0 ? <section className="empty-state"><h2>{t("problem.noLightweight")}</h2><p>可以在上方导入单题，也可以从比赛详情中选择题目加入题库。</p></section> : null}
      {items === null && !failed ? <section className="empty-state" aria-busy="true"><p>{t("problem.loadingLocal")}</p></section> : null}
    </div>
  );
}

function ContestPlacementPanel({
  contestId,
  placements,
  error,
  editor,
  busy,
  onRetry,
  onEdit,
  onSaved,
  onBusy,
}: {
  contestId: number;
  placements: ContestLibraryPlacementDto[] | null;
  error: string | null;
  editor: ContestLibraryPlacementDto | "new" | null;
  busy: boolean;
  onRetry: () => void;
  onEdit: (value: ContestLibraryPlacementDto | "new" | null) => void;
  onSaved: () => void;
  onBusy: (value: boolean) => void;
}) {
  const [families, setFamilies] = useState<ContestLibraryFamilyDto[]>([]);
  const [series, setSeries] = useState<ContestLibrarySeriesDto[]>([]);
  const [familyId, setFamilyId] = useState(0);
  const [seriesId, setSeriesId] = useState<number | null>(null);
  const [yearId, setYearId] = useState<number | null>(null);
  const [yearEntities, setYearEntities] = useState<ContestLibraryYearDto[]>([]);
  const [ordinal, setOrdinal] = useState("");
  const [formError, setFormError] = useState<string | null>(null);
  const [removeTarget, setRemoveTarget] = useState<ContestLibraryPlacementDto | null>(null);
  const removeButtonRef = useRef<HTMLButtonElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);
  const seriesRequest = useRef(0);

  useEffect(() => {
    if (editor === null) return;
    let active = true;
    listContestLibraryFamilies().then((next) => {
      if (!active) return;
      setFamilies(next);
      const nextFamily = editor === "new" ? next[0]?.familyId ?? 0 : editor.familyId;
      setFamilyId(nextFamily);
      setSeriesId(editor === "new" ? null : editor.seriesId);
      setYearId(editor === "new" ? null : editor.yearId);
      setOrdinal(editor === "new" || editor.ordinal === null ? "" : String(editor.ordinal));
      setSeries([]);
      const request = ++seriesRequest.current;
      if (nextFamily > 0) listContestLibrarySeries(nextFamily)
        .then((rows) => { if (active && request === seriesRequest.current) setSeries(rows); })
        .catch((cause) => { if (active && request === seriesRequest.current) setFormError(contestLibraryErrorMessage(cause)); });
    }).catch((cause) => { if (active) setFormError(contestLibraryErrorMessage(cause)); });
    listContestLibraryYearEntities().then((rows) => { if (active) setYearEntities(rows); }).catch(() => {});
    return () => { active = false; };
  }, [editor]);

  useEffect(() => {
    if (!removeTarget) return;
    const dialog = dialogRef.current;
    dialog?.querySelector<HTMLElement>("button")?.focus();
    const close = (event: KeyboardEvent) => {
      if (event.key === "Escape") { setRemoveTarget(null); queueMicrotask(() => removeButtonRef.current?.focus()); }
    };
    document.addEventListener("keydown", close);
    return () => document.removeEventListener("keydown", close);
  }, [removeTarget]);

  const changeFamily = (next: number) => {
    setFamilyId(next); setSeriesId(null); setSeries([]); setFormError(null);
    const request = ++seriesRequest.current;
    if (next > 0) listContestLibrarySeries(next).then((rows) => { if (request === seriesRequest.current) setSeries(rows); }).catch((cause) => { if (request === seriesRequest.current) setFormError(contestLibraryErrorMessage(cause)); });
  };
  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); if (busy || familyId <= 0) return;
    onBusy(true); setFormError(null);
    try {
      const values = { familyId, seriesId, yearId, ordinal: ordinal === "" ? null : Number(ordinal) };
      if (editor === "new") await createContestLibraryPlacement({ contestId, ...values });
      else if (editor) await updateContestLibraryPlacement({ placementId: editor.placementId, ...values });
      onSaved();
    } catch (cause) { setFormError(contestLibraryErrorMessage(cause)); }
    finally { onBusy(false); }
  };
  const remove = async () => {
    if (!removeTarget || busy) return;
    onBusy(true); setFormError(null);
    try { await removeContestLibraryPlacement(removeTarget.placementId); setRemoveTarget(null); onSaved(); }
    catch (cause) { setFormError(contestLibraryErrorMessage(cause)); }
    finally { onBusy(false); }
  };

  return <section className="content-panel contest-placement-panel" aria-label={t("contest.placementsAria")}>
    <div className="contest-placement-panel__header"><div><h2>{t("contest.placements")}</h2><p>{t("contest.placementsDescription")}</p></div><button className="primary-action" onClick={() => onEdit("new")} type="button">{t("contest.addPlacement")}</button></div>
    {error ? <div role="alert"><p>{error}</p><button className="secondary-action" onClick={onRetry} type="button">{t("common.retry")}</button></div> : null}
    {placements === null && !error ? <p aria-busy="true">{t("contest.loadingPlacements")}</p> : null}
    {placements?.length === 0 ? <p className="safe-note">{t("contest.noPlacement")}</p> : null}
    {placements?.length ? <ul className="placement-list">{placements.map((item) => <li key={item.placementId}><div><strong>{item.familyName}</strong><span>{item.seriesName === null || item.year === null ? t("contest.needsRepair") : `${item.seriesName} \u00b7 ${item.year}${item.ordinal === null ? "" : ` \u00b7 #${String(item.ordinal).padStart(2, "0")}`}`}</span></div><div className="action-row"><button className="secondary-action" onClick={() => onEdit(item)} type="button">{t("contest.edit")}</button><button className="danger-action" onClick={() => setRemoveTarget(item)} ref={removeButtonRef} type="button">{t("contest.removePlacement")}</button></div></li>)}</ul> : null}
    {editor ? <form className="placement-form" onSubmit={submit}><h3>{editor === "new" ? t("contest.addPlacementTitle") : t("contest.editPlacementTitle")}</h3><label>{t("contest.family")}<select disabled={busy} onChange={(event) => changeFamily(Number(event.currentTarget.value))} required value={familyId}>{families.map((family) => <option key={family.familyId} value={family.familyId}>{family.displayName}</option>)}</select></label><label>{t("contest.series")}<select disabled={busy} onChange={(event) => setSeriesId(event.currentTarget.value === "" ? null : Number(event.currentTarget.value))} required value={seriesId ?? ""}><option value="">{t("contest.selectSeries")}</option>{series.map((item) => <option key={item.seriesId} value={item.seriesId}>{item.displayName}</option>)}</select></label><label>{t("contest.year")}<select disabled={busy} onChange={(event) => setYearId(event.currentTarget.value === "" ? null : Number(event.currentTarget.value))} required value={yearId ?? ""}><option value="">{t("contest.selectYear")}</option>{yearEntities.map((item) => <option key={item.yearId} value={item.yearId}>{item.value}</option>)}</select></label><label>{t("contest.ordinal")}<input disabled={busy} inputMode="numeric" min="1" onChange={(event) => setOrdinal(event.currentTarget.value)} placeholder={t("contest.optional")} type="number" value={ordinal} /></label>{formError ? <p className="error-message" role="alert">{formError}</p> : null}<div className="action-row"><button className="primary-action" disabled={busy || familyId <= 0 || seriesId === null || yearId === null} type="submit">{busy ? t("contest.saving") : t("contest.savePlacement")}</button><button className="secondary-action" disabled={busy} onClick={() => onEdit(null)} type="button">{t("common.cancel")}</button></div></form> : null}
    {removeTarget ? <div className="modal-backdrop"><div aria-describedby="remove-placement-description" aria-labelledby="remove-placement-title" aria-modal="true" ref={dialogRef} role="dialog"><h2 id="remove-placement-title">{t("contest.removePlacementQuestion")}</h2><p id="remove-placement-description">{t("contest.removePlacementDescription", { family: removeTarget.familyName })}</p><div className="action-row"><button className="danger-action" disabled={busy} onClick={() => void remove()} type="button">{t("contest.removePlacement")}</button><button className="secondary-action" disabled={busy} onClick={() => { setRemoveTarget(null); queueMicrotask(() => removeButtonRef.current?.focus()); }} type="button">{t("common.cancel")}</button></div></div></div> : null}
  </section>;
}

function ContestDetail({ contestId, navigate }: { contestId: number; navigate: Navigate }) {
  const [showLibrarySelection, setShowLibrarySelection] = useState(false);
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [detail, setDetail] = useState<ContestDetailDto | null>(null);
  const [failed, setFailed] = useState(false);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [facts, setFacts] = useState<Record<string, ContestFinalResultDto>>({});
  const [upsolveDecisions, setUpsolveDecisions] = useState<Record<string, ContestUpsolveDecisionDto>>({});
  const [correctingIndex, setCorrectingIndex] = useState<string | null>(null);
  const [analysisRaw, setAnalysisRaw] = useState("");
  const [analysisPreview, setAnalysisPreview] = useState<ContestAiAnalysisPreviewDto | null>(null);
  const [analysisBusy, setAnalysisBusy] = useState(false);
  const [deletePreview, setDeletePreview] = useState<ContestDeletePreviewDto | null>(null);
  const [managing, setManaging] = useState(false);
  const [placements, setPlacements] = useState<ContestLibraryPlacementDto[] | null>(null);
  const [placementError, setPlacementError] = useState<string | null>(null);
  const [placementEditor, setPlacementEditor] = useState<ContestLibraryPlacementDto | "new" | null>(null);
  const [placementBusy, setPlacementBusy] = useState(false);
  const loadPlacements = () => {
    setPlacementError(null);
    listContestLibraryPlacements(contestId).then(setPlacements).catch((error) => setPlacementError(contestLibraryErrorMessage(error)));
  };
  useEffect(() => { getContestDetail(contestId).then(setDetail).catch(() => setFailed(true)); loadPlacements(); }, [contestId]);
  useEffect(() => { if (detail) headingRef.current?.focus(); }, [detail]);
  if (failed) return <section className="empty-state" role="alert"><h1 ref={headingRef} tabIndex={-1}>{t("contest.detailUnavailable")}</h1><p>{t("contest.detailUnavailableDescription")}</p></section>;
  if (!detail) return <section className="empty-state" aria-busy="true"><h1 ref={headingRef} tabIndex={-1}>{t("contest.loadingDetail")}</h1></section>;
  const submitFacts = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault(); setSaving(true); setMessage(null);
    try {
      const next = await completeContestFacts(contestId, detail.problems.map((problem) => ({ index: problem.index, finalContestResult: facts[problem.index] ?? "unknown", upsolveDecision: upsolveDecisions[problem.index] ?? "undecided" })));
      setDetail(next); setMessage("赛后事实快照已完成。比赛结果将保留为历史事实。");
    } catch (error) { setMessage(contestFactsErrorMessage(error)); }
    finally { setSaving(false); }
  };
  const correctFacts = async (problem: ContestDetailDto["problems"][number]) => {
    const finalContestResult = facts[problem.index] ?? problem.finalContestResult ?? "unknown";
    const upsolveDecision = upsolveDecisions[problem.index] ?? problem.upsolveDecision;
    setCorrectingIndex(problem.index); setMessage(null);
    try { setDetail(await correctContestProblemFacts(contestId, problem.index, finalContestResult, upsolveDecision)); setMessage("纠错已保存，并保留 Correction Event。"); }
    catch (error) { setMessage(contestCorrectionErrorMessage(error)); }
    finally { setCorrectingIndex(null); }
  };
  const previewAnalysis = async () => {
    setAnalysisBusy(true); setMessage(null);
    try { setAnalysisPreview(await previewContestAiAnalysis(contestId, analysisRaw)); }
    catch { setMessage("分析预览失败，原始文本没有保存。"); }
    finally { setAnalysisBusy(false); }
  };
  const saveAnalysis = async () => {
    setAnalysisBusy(true); setMessage(null);
    try { const next = await saveContestAiAnalysis(contestId, analysisRaw); setDetail(next); setAnalysisPreview(null); setMessage("赛后分析已保存，比赛事实和学习状态没有改变。"); }
    catch { setMessage("分析未保存，现有分析和比赛事实保持不变。"); }
    finally { setAnalysisBusy(false); }
  };
  const toggleArchive = async () => { setManaging(true); setMessage(null); try { setDetail(await setContestArchived(contestId, !detail.archived)); } catch { setMessage("比赛归档状态没有改变。"); } finally { setManaging(false); } };
  const loadDeletePreview = async () => { setManaging(true); setMessage(null); try { setDeletePreview(await previewDeleteContest(contestId)); } catch { setMessage("删除影响预览不可用，任何内容都没有删除。"); } finally { setManaging(false); } };
  const confirmDelete = async () => { setManaging(true); setMessage(null); try { await deleteContest(contestId); navigate("/contests", { replace: true }); } catch { setMessage("比赛未删除，现有事实和题目保持不变。"); setManaging(false); } };
  return <>
    <PageHeader eyebrow="M7 · 比赛事实" headingRef={headingRef} title={detail.title} />
    <button className="secondary-action" type="button" onClick={() => setShowLibrarySelection(true)}>选择比赛题加入我的题库</button>
    {showLibrarySelection ? <ProblemLibrarySelection key={contestId} contestId={contestId} onClose={() => setShowLibrarySelection(false)} /> : null}
    <section className="content-panel"><p>Codeforces {detail.contestId} · {detail.contestDate ?? "日期缺失"} · {detail.importStatus === "complete" ? "导入完整" : "导入不完整"} · {detail.factsStatus === "completed" ? "赛后整理已完成" : "待赛后整理"}</p><ExternalSourceLink url={detail.sourceUrl}>{t("contest.openOriginal")}</ExternalSourceLink></section>
    <ContestPlacementPanel contestId={contestId} placements={placements} error={placementError} editor={placementEditor} busy={placementBusy} onRetry={loadPlacements} onEdit={setPlacementEditor} onSaved={() => { setPlacementEditor(null); loadPlacements(); }} onBusy={setPlacementBusy} />
    <ContestParticipationPanel key={"participation-" + contestId} contestId={contestId} />
    <section className="content-panel contest-management" aria-label={t("contest.management")}><h2>{t("contest.management")}</h2><div className="action-row"><button className="secondary-action" disabled={managing} onClick={() => void toggleArchive()} type="button">{detail.archived ? t("contest.restoreAction") : t("contest.archiveAction")}</button>{deletePreview ? null : <button className="danger-action" disabled={managing} onClick={() => void loadDeletePreview()} type="button">{t("contest.previewDelete")}</button>}</div>{deletePreview ? <div role="alert"><p>{t("contest.deletePreview", { title: deletePreview.contestTitle, relationships: deletePreview.relationshipCount })}</p><p>{t("contest.deletePreserve", { preserved: deletePreview.preservedProblemCount, cleanup: deletePreview.cleanupProblemCount })}</p><div className="action-row"><button className="secondary-action" onClick={() => setDeletePreview(null)} type="button">{t("common.cancel")}</button><button className="danger-action" disabled={managing} onClick={() => void confirmDelete()} type="button">{t("contest.deleteAction")}</button></div></div> : null}</section>
    <form className="content-panel contest-facts" onSubmit={submitFacts} aria-label={t("contest.factsAria")}><h2>{t("contest.problems")}</h2><p>比赛结果与赛后补题决策是历史快照；当前学习状态始终实时读取，不会覆盖它们。</p><ul className="contest-facts-list">{detail.problems.map((problem) => <li key={problem.index}><button className="list-link" onClick={() => navigate(`/problems/${problem.contestId}/${problem.index}`)} type="button"><strong>{problem.index}. {displayProblemTitle(problem.index, problem.title)}</strong><span>当前学习状态：{learningStatusLabel(problem.liveLearningStatus)}</span></button><label>比赛最终结果<select disabled={saving || correctingIndex === problem.index} value={facts[problem.index] ?? problem.finalContestResult ?? "unknown"} onChange={(event) => { const value = event.currentTarget.value as ContestFinalResultDto; setFacts((current) => ({ ...current, [problem.index]: value })); }}>{contestResultOptions.map(([value, label]) => <option key={value} value={value}>{label}</option>)}</select></label><label>比赛结束时补题决策<select disabled={saving || correctingIndex === problem.index} value={upsolveDecisions[problem.index] ?? problem.upsolveDecision} onChange={(event) => { const value = event.currentTarget.value as ContestUpsolveDecisionDto; setUpsolveDecisions((current) => ({ ...current, [problem.index]: value })); }}>{contestUpsolveOptions.map(([value, label]) => <option key={value} value={value}>{label}</option>)}</select></label>{detail.factsStatus === "completed" ? <button className="secondary-action" disabled={correctingIndex === problem.index} onClick={() => void correctFacts(problem)} type="button">{correctingIndex === problem.index ? "保存纠错中…" : "保存纠错"}</button> : null}</li>)}</ul>{detail.factsStatus === "pending" ? <button className="primary-action" disabled={saving || detail.importStatus !== "complete" || detail.contestDate === null} type="submit">{saving ? "保存中…" : "完成赛后整理"}</button> : null}{message ? <p aria-live="polite" className="system-caption">{message}</p> : null}</form>
    {detail.corrections.length ? <section className="content-panel"><h2>{t("contest.correctionHistory")}</h2><ul className="detail-list">{detail.corrections.map((event) => <li key={event.correctionId}><strong>{event.problemIndex} · {event.field === "finalContestResult" ? "比赛结果" : "补题决策"}</strong><span>{event.oldValue} → {event.newValue} · {event.correctedAtUtc}</span></li>)}</ul></section> : null}
    <section className="content-panel contest-analysis" aria-label={t("contest.analysisAria")}><h2>{t("contest.analysisTitle")}</h2><p>{t("contest.analysisDescription")}</p><label>{t("contest.rawText")}<textarea aria-label={t("contest.analysisRawAria")} rows={8} value={analysisRaw} onInput={(event) => { setAnalysisRaw(event.currentTarget.value); setAnalysisPreview(null); }} /></label><div className="action-row"><button className="secondary-action" disabled={analysisBusy || analysisRaw.trim() === ""} onClick={() => void previewAnalysis()} type="button">{t("contest.parsePreview")}</button><button className="primary-action" disabled={analysisBusy || !analysisPreview} onClick={() => void saveAnalysis()} type="button">{detail.aiAnalysis ? t("contest.replaceAnalysis") : t("contest.saveAnalysis")}</button></div>{analysisPreview ? <div aria-live="polite"><strong>{t("contest.preview", { status: analysisPreview.parseStatus.toUpperCase() })}</strong><pre>{analysisPreview.parsedProjectionJson}</pre></div> : null}{detail.aiAnalysis ? <details><summary>{t("contest.savedAnalysis", { status: detail.aiAnalysis.parseStatus.toUpperCase() })}</summary><pre>{detail.aiAnalysis.rawText}</pre><p>{t("contest.updated", { date: detail.aiAnalysis.updatedAtUtc })}</p></details> : <p>{t("contest.noAnalysis")}</p>}</section>
  </>;
}

const contestResultOptions: Array<[ContestFinalResultDto, string]> = [["unknown", "未知 / 未记录"], ["notAttempted", "未尝试"], ["accepted", "AC"], ["wrongAnswer", "WA"], ["timeLimitExceeded", "TLE"], ["memoryLimitExceeded", "MLE"], ["runtimeError", "RE"], ["compilationError", "CE"], ["otherFailed", "其他未通过"]];
const contestUpsolveOptions: Array<[ContestUpsolveDecisionDto, string]> = [["undecided", "未决定"], ["planned", "计划补"], ["notPlanned", "暂不补"]];
function contestFactsErrorMessage(error: unknown): string { const code = String(error); if (code.includes("contest_import_incomplete")) return "全部题面导入完整后才能完成赛后整理。"; if (code.includes("contest_date_missing")) return "比赛日期缺失，暂时不能形成正式快照。"; if (code.includes("contest_problem_set_mismatch")) return "题目列表发生变化，请重新加载后再试。"; if (code.includes("contest_facts_already_completed")) return "赛后事实快照已经完成；后续修改必须通过纠错事件。"; return "赛后事实未保存，本地已有历史保持不变。"; }
function contestCorrectionErrorMessage(error: unknown): string { const code = String(error); if (code.includes("contest_correction_no_change")) return "没有需要保存的事实变化。"; if (code.includes("contest_facts_not_completed")) return "完成赛后整理后才能记录纠错。"; return "纠错未保存，现有比赛事实保持不变。"; }

type ProblemKnowledgeCandidate = KnowledgeCandidateDto | CanonicalKnowledgeCandidateDto;

function ProblemDetail({ contestId = 0, index = "", problemId, navigate }: { contestId?: number; index?: string; problemId?: string; navigate: Navigate }) {
  const canonical = problemId !== undefined;
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  const [detail, setDetail] = useState<LightweightProblemDetailDto | null>(null);
  const [canonicalDetail, setCanonicalDetail] = useState<CanonicalProblemDetailDto | null>(null);
  const [renderedHtml, setRenderedHtml] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const [creatingNote, setCreatingNote] = useState(false);
  const [noteMessage, setNoteMessage] = useState<string | null>(null);
  const [noteReadState, setNoteReadState] = useState<PersonalNoteReadStateDto | null>(null);
  const [noteReadFailed, setNoteReadFailed] = useState(false);
  const [openingNote, setOpeningNote] = useState(false);
  const [openNoteFailed, setOpenNoteFailed] = useState(false);
  const [copyMessage, setCopyMessage] = useState<string | null>(null);
  const [relocationCandidates, setRelocationCandidates] = useState<PersonalNoteRelocationCandidateDto[] | null>(null);
  const [relocationMessage, setRelocationMessage] = useState<string | null>(null);
  const [repairingPath, setRepairingPath] = useState<string | null>(null);
  const [showMissingNoteDeleteConfirm, setShowMissingNoteDeleteConfirm] = useState(false);
  const [confirmingMissingNoteDelete, setConfirmingMissingNoteDelete] = useState(false);
  const [lifecycleAction, setLifecycleAction] = useState<ProblemLifecycleActionDto | null>(null);
  const [lifecycleMessage, setLifecycleMessage] = useState<string | null>(null);
  const [showDeletePreview, setShowDeletePreview] = useState(false);
  const [deletingNote, setDeletingNote] = useState(false);
  const [startingReview, setStartingReview] = useState(false);
  const [reviewMessage, setReviewMessage] = useState<string | null>(null);
  const [knowledgeCandidates, setKnowledgeCandidates] = useState<ProblemKnowledgeCandidate[]>([]);
  const [candidateMessage, setCandidateMessage] = useState<string | null>(null);
  const [busyCandidate, setBusyCandidate] = useState<string | null>(null);
  const noteReadSequence = useRef(0);
  const mounted = useRef(true);
  const displayedNotePath = noteReadState?.state === "ready"
    ? noteReadState.vaultRelativePath
    : noteReadState?.state === "locationAnomaly" || noteReadState?.state === "vaultUnavailable"
      ? noteReadState.lastKnownPath
      : (canonical ? canonicalDetail?.personalNote?.vaultRelativePath : detail?.personalNote?.vaultRelativePath);
  const refreshPersonalNote = useCallback(async () => {
    const sequence = ++noteReadSequence.current;
    try {
      const readState = canonical
        ? await getPersonalNoteProjectionById(problemId!)
        : await getPersonalNoteProjection(contestId, index);
      if (!mounted.current || sequence !== noteReadSequence.current) return;
      setNoteReadState(readState);
      setNoteReadFailed(false);
    } catch {
      if (!mounted.current || sequence !== noteReadSequence.current) return;
      setNoteReadFailed(true);
    }
  }, [canonical, contestId, index, problemId]);
  useEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);
  useEffect(() => {
    let active = true;
    const objectUrls: string[] = [];
    setNoteReadState(null);
    setNoteReadFailed(false);
    const detailRequest = canonical
      ? getCanonicalProblemDetail(problemId!)
      : getLightweightProblemDetail(contestId, index);
    detailRequest.then(async (nextDetail) => {
      if (!active) return;
      if (canonical) {
        setCanonicalDetail(nextDetail as CanonicalProblemDetailDto);
      } else {
        setDetail(nextDetail as LightweightProblemDetailDto);
      }
      if (nextDetail.identityType === "personal") {
        if (canonical) {
          try { setKnowledgeCandidates(await loadKnowledgeCandidatesById(problemId!)); }
          catch { setCandidateMessage(t("problem.suggestionError")); }
        }
      }
      if (nextDetail.identityType === "personal") {
        await refreshPersonalNote();
        try { setKnowledgeCandidates(canonical ? await loadKnowledgeCandidatesById(problemId!) : await loadKnowledgeCandidates(contestId, index)); }
        catch { setCandidateMessage(t("problem.suggestionError")); }
      }
      if (nextDetail.statement.state !== "ready") return;
      const assets = canonical
        ? await getCanonicalStatementAssets(problemId!)
        : await getStatementAssets(contestId, index);
      if (!active) return;
      const assetUrls = new Map<string, string>();
      for (const asset of assets) {
        const objectUrl = URL.createObjectURL(new Blob([new Uint8Array(asset.bytes)], { type: asset.mediaType }));
        objectUrls.push(objectUrl);
        assetUrls.set(asset.localRef, objectUrl);
      }
      setRenderedHtml(sanitizeStatementForRender(nextDetail.statement.sanitizedHtml, assetUrls));
    }).catch(() => { if (active) setFailed(true); });
    return () => {
      active = false;
      noteReadSequence.current += 1;
      for (const objectUrl of objectUrls) URL.revokeObjectURL(objectUrl);
    };
  }, [canonical, contestId, index, problemId, refreshPersonalNote]);
  useEffect(() => {
    if ((canonical ? canonicalDetail?.identityType : detail?.identityType) !== "personal") return;
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const revalidate = () => { void refreshPersonalNote(); };
    window.addEventListener("focus", revalidate);
    onPersonalNoteInvalidated(revalidate)
      .then((nextUnlisten) => {
        if (disposed) nextUnlisten();
        else unlisten = nextUnlisten;
      })
      .catch(() => undefined);
    return () => {
      disposed = true;
      window.removeEventListener("focus", revalidate);
      unlisten?.();
    };
  }, [canonical, canonicalDetail?.identityType, detail?.identityType, refreshPersonalNote]);
  const createNote = async () => {
    if (creatingNote) return;
    setCreatingNote(true);
    setNoteMessage(null);
    try {
      if (canonical) {
        await createPersonalNoteById(problemId!);
        const nextDetail = await getCanonicalProblemDetail(problemId!);
        setCanonicalDetail(nextDetail);
        setNoteMessage(t("problem.noteCreated"));
        if (nextDetail.identityType === "personal") await refreshPersonalNote();
        return;
      }
      await createPersonalNote(contestId, index);
      const nextDetail = await getLightweightProblemDetail(contestId, index);
      setDetail(nextDetail);
      setNoteMessage(t("problem.noteCreated"));
      if (nextDetail.identityType === "personal") {
        await refreshPersonalNote();
      }
    } catch (error) {
      setNoteMessage(
        error === "note_target_exists"
          ? t("problem.noteExists")
          : t("problem.noteCreateError"),
      );
    } finally {
      setCreatingNote(false);
    }
  };
  const openInObsidian = async () => {
    if (openingNote) return;
    setOpeningNote(true);
    setOpenNoteFailed(false);
    setCopyMessage(null);
    try {
      if (canonical) await openPersonalNoteInObsidianById(problemId!);
      else await openPersonalNoteInObsidian(contestId, index);
    } catch {
      setOpenNoteFailed(true);
    } finally {
      setOpeningNote(false);
    }
  };
  const copyNotePath = async () => {
    if (!displayedNotePath) return;
    try {
      await navigator.clipboard.writeText(displayedNotePath);
      setCopyMessage(t("problem.pathCopied"));
    } catch {
      setCopyMessage(t("problem.copyPathFallback", { path: displayedNotePath }));
    }
  };
  const findRelocationCandidates = async () => {
    setRelocationMessage(null);
    try {
      setRelocationCandidates(canonical
        ? await getPersonalNoteRelocationCandidatesById(problemId!)
        : await getPersonalNoteRelocationCandidates(contestId, index));
    } catch {
      setRelocationMessage(t("problem.locationsError"));
    }
  };
  const confirmRelocationCandidate = async (vaultRelativePath: string) => {
    if (repairingPath) return;
    setRepairingPath(vaultRelativePath);
    setRelocationMessage(null);
    try {
      if (canonical) await rebindPersonalNoteById(problemId!, vaultRelativePath);
      else await rebindPersonalNote(contestId, index, vaultRelativePath);
      setRelocationCandidates(null);
      setRelocationMessage(t("problem.rebound"));
      await refreshPersonalNote();
    } catch (error) {
      const code = String(error);
      setRelocationMessage(code.includes("occupied")
        ? t("problem.occupiedError")
        : t("problem.rebindError"));
    } finally {
      setRepairingPath(null);
    }
  };
  const confirmMissingNoteDeleted = async () => {
    if (confirmingMissingNoteDelete) return;
    setConfirmingMissingNoteDelete(true);
    setRelocationMessage(null);
    try {
      const lifecycle = canonical
        ? await confirmPersonalNoteDeletedById(problemId!)
        : await confirmPersonalNoteDeleted(contestId, index);
      setDetail((current) => current ? {
        ...current,
        identityType: "lightweight",
        personalNote: null,
        lifecycle,
      } : current);
      if (canonical) setCanonicalDetail((current) => current ? { ...current, identityType: "lightweight", personalNote: null, lifecycle } : current);
      setNoteReadState(null);
      setShowMissingNoteDeleteConfirm(false);
      setNoteMessage(t("problem.missingConfirmed"));
    } catch (error) {
      const code = String(error);
      setRelocationMessage(code.includes("review_in_progress")
        ? t("problem.reviewInProgress")
        : code.includes("vault_unavailable")
          ? t("problem.vaultDeleteBlocked")
          : t("problem.confirmDeleteError"));
    } finally {
      setConfirmingMissingNoteDelete(false);
    }
  };
  const runLifecycleAction = async (action: ProblemLifecycleActionDto) => {
    if (lifecycleAction) return;
    setLifecycleAction(action);
    setLifecycleMessage(null);
    try {
      const lifecycle = canonical
        ? await transitionProblemLifecycleById(problemId!, action)
        : await transitionProblemLifecycle(contestId, index, action);
      if (canonical) setCanonicalDetail((current) => current ? { ...current, lifecycle } : current);
      else setDetail((current) => current ? { ...current, lifecycle } : current);
      setLifecycleMessage(t("problem.lifecycleSaved"));
    } catch {
      setLifecycleMessage(t("problem.lifecycleError"));
    } finally {
      setLifecycleAction(null);
    }
  };
  const confirmDeletePersonalNote = async () => {
    if (deletingNote) return;
    setDeletingNote(true);
    setNoteMessage(null);
    try {
      const lifecycle = canonical
        ? await deletePersonalNoteById(problemId!)
        : await deletePersonalNote(contestId, index);
      setDetail((current) => current ? {
        ...current,
        identityType: "lightweight",
        personalNote: null,
        lifecycle,
      } : current);
      if (canonical) setCanonicalDetail((current) => current ? { ...current, identityType: "lightweight", personalNote: null, lifecycle } : current);
      setNoteReadState(null);
      setShowDeletePreview(false);
      setNoteMessage(t("problem.noteDeleted"));
    } catch (error) {
      setNoteMessage(
        String(error).includes("review_in_progress")
          ? t("problem.noteDeleteBlocked")
          : t("problem.noteDeleteError"),
      );
    } finally {
      setDeletingNote(false);
    }
  };
  const beginReview = async () => {
    if (startingReview) return;
    setStartingReview(true);
    setReviewMessage(null);
    try {
      const attempt = canonical
        ? await startOrResumeReviewById(problemId!)
        : await startOrResumeReview(contestId, index);
      navigate(`/review/${attempt.attemptId}`);
    } catch {
      setReviewMessage(t("problem.reviewStartError"));
    } finally {
      setStartingReview(false);
    }
  };
  const updateCandidate = async (candidate: ProblemKnowledgeCandidate, disposition: ProblemKnowledgeCandidate["disposition"]) => {
    if (busyCandidate) return;
    setBusyCandidate(candidate.fingerprint);
    setCandidateMessage(null);
    try {
      const updated = canonical
        ? await setKnowledgeCandidateDispositionById(problemId!, candidate.fingerprint, disposition)
        : await setKnowledgeCandidateDisposition(contestId, index, candidate.fingerprint, disposition);
      setKnowledgeCandidates((current) => current.map((item) => item.fingerprint === updated.fingerprint ? updated : item));
      setCandidateMessage(disposition === "ignored"
          ? "已忽略建议，没有修改 Markdown 或关系。"
          : "建议已退回待处理。" );
    } catch {
      setCandidateMessage(t("problem.suggestionError"));
    } finally { setBusyCandidate(null); }
  };
  const acceptCandidate = async (candidate: ProblemKnowledgeCandidate) => {
    if (busyCandidate || !candidate.knowledgeNodeId) return;
    setBusyCandidate(candidate.fingerprint);
    setCandidateMessage(null);
    try {
      if (canonical) await acceptExistingKnowledgeCandidateById(problemId!, candidate.fingerprint, candidate.knowledgeNodeId);
      else await acceptExistingKnowledgeCandidate(contestId, index, candidate.fingerprint, candidate.knowledgeNodeId);
      setCandidateMessage(t("problem.knowledgeAccepted"));
      try {
        setKnowledgeCandidates(canonical ? await loadKnowledgeCandidatesById(problemId!) : await loadKnowledgeCandidates(contestId, index));
        if (!canonical) await refreshPersonalNote();
      } catch {
        setKnowledgeCandidates((current) => current.filter((item) => item.fingerprint !== candidate.fingerprint));
      }
    } catch {
      setCandidateMessage(t("problem.knowledgePatchError"));
    } finally { setBusyCandidate(null); }
  };
  const acceptCandidateIntent = async (candidate: ProblemKnowledgeCandidate) => {
    if (busyCandidate || candidate.knowledgeNodeId || candidate.disposition !== "pending") return;
    setBusyCandidate(candidate.fingerprint);
    setCandidateMessage(null);
    try {
      const updated = canonical
        ? await setKnowledgeCandidateDispositionById(problemId!, candidate.fingerprint, "acceptedIntent")
        : await setKnowledgeCandidateDisposition(contestId, index, candidate.fingerprint, "acceptedIntent");
      setKnowledgeCandidates((current) => current.map((item) => item.fingerprint === updated.fingerprint ? { ...item, ...updated } : item));
      setCandidateMessage("仅保存意图，没有创建 Markdown、知识节点或正式关系。");
    } catch {
      setCandidateMessage(t("problem.intentError"));
    } finally { setBusyCandidate(null); }
  };
  if (failed) return <section className="empty-state" role="alert"><h1 ref={headingRef} tabIndex={-1}>{t("problem.unavailable")}</h1><p>{t("problem.unavailableDescription")}</p></section>;
  if (canonical) {
    if (!canonicalDetail) return <section className="empty-state" aria-busy="true"><h1 ref={headingRef} tabIndex={-1}>{t("problem.loading")}</h1><p>{t("problem.readingSnapshot")}</p></section>;
    return <div className="problem-detail-page">
      <PageHeader eyebrow={t("problem.canonicalEyebrow")} headingRef={headingRef} title={displayProblemTitle("", canonicalDetail.title)} />
      <section className="content-panel problem-overview">
        <p>{canonicalDetail.rating ? t("problem.rating", { rating: canonicalDetail.rating }) : ""} · {canonicalDetail.identityType === "personal" ? t("problem.personal") : t("problem.lightweight")}</p>
        {/^https?:\/\//.test(canonicalDetail.sourceUrl) ? <ExternalSourceLink url={canonicalDetail.sourceUrl}>{t("problem.openOriginal")}</ExternalSourceLink> : <p className="system-caption">本地录入题目</p>}
        <ProblemActions key={problemId} value={canonicalDetail} target={{ problemId: problemId! }} onSaved={async () => setCanonicalDetail(await getCanonicalProblemDetail(problemId!))} onDeleted={() => navigate("/problems", { replace: true })} />
        {canonicalDetail.personalNote ? <p className="safe-note">{t("problem.personalMarkdown")}：<code>{canonicalDetail.personalNote.vaultRelativePath}</code></p> : null}
        {canonicalDetail.identityType === "personal" ? <p><strong>{t("problem.currentStatus")}</strong> {learningStatusLabel(canonicalDetail.lifecycle.learningStatus)}</p> : null}
        {noteMessage ? <p aria-live="polite" className="system-caption">{noteMessage}</p> : null}
      </section>
        <section className="content-panel" aria-labelledby="canonical-personal-note-heading">
          <h2 id="canonical-personal-note-heading">{t("problem.personalMarkdown")}</h2>
          {canonicalDetail.identityType === "lightweight" ? <button className="primary-action" disabled={creatingNote} onClick={() => void createNote()} type="button">{creatingNote ? t("problem.creating") : t("problem.createPersonal")}</button> : null}
          {canonicalDetail.personalNote ? <p className="safe-note"><code>{displayedNotePath}</code></p> : <p className="safe-note">还没有个人笔记，可以先复制提示词整理题解。</p>}
          {noteReadState?.state === "ready" ? <div className="action-row"><button className="secondary-action" disabled={openingNote} onClick={() => void openInObsidian()} type="button">{openingNote ? t("problem.opening") : t("knowledge.openObsidian")}</button><button className="secondary-action" onClick={() => void copyNotePath()} type="button">{t("problem.copyPath")}</button><button className="secondary-action" onClick={() => setShowDeletePreview(true)} type="button">{t("problem.deleteNote")}</button></div> : null}
          {noteReadState?.state === "locationAnomaly" ? <div className="action-row"><button className="secondary-action" onClick={() => void findRelocationCandidates()} type="button">{t("problem.findLocations")}</button><button className="secondary-action" onClick={() => setShowMissingNoteDeleteConfirm(true)} type="button">{t("problem.confirmMissing")}</button></div> : null}
          {relocationCandidates ? <ul>{relocationCandidates.map((candidate) => <li key={candidate.vaultRelativePath}><code>{candidate.vaultRelativePath}</code>{candidate.occupied ? ` (${t("problem.occupied")})` : ""}{!candidate.occupied ? <button className="secondary-action" disabled={repairingPath !== null} onClick={() => void confirmRelocationCandidate(candidate.vaultRelativePath)} type="button">{t("problem.rebind")}</button> : null}</li>)}</ul> : null}
          {showMissingNoteDeleteConfirm ? <div className="action-row"><button className="primary-action" disabled={confirmingMissingNoteDelete} onClick={() => void confirmMissingNoteDeleted()} type="button">{confirmingMissingNoteDelete ? t("problem.confirming") : t("common.confirm")}</button><button className="secondary-action" onClick={() => setShowMissingNoteDeleteConfirm(false)} type="button">{t("common.cancel")}</button></div> : null}
          {openNoteFailed ? <p role="alert" className="system-caption">{t("problem.openError")}</p> : null}
          {noteReadFailed ? <p role="alert" className="system-caption">{t("problem.readError")}</p> : null}
          {showDeletePreview ? <div className="action-row"><button className="primary-action" disabled={deletingNote} onClick={() => void confirmDeletePersonalNote()} type="button">{deletingNote ? t("problem.deleting") : t("problem.confirmDelete")}</button><button className="secondary-action" onClick={() => setShowDeletePreview(false)} type="button">{t("common.cancel")}</button></div> : null}
          <NotePromptPanel key={problemId} readState={noteReadState} />
        </section>
      {canonicalDetail.identityType === "personal" ? <>
        {noteReadState?.state === "vaultUnavailable" ? <VaultUnavailableNotice /> : null}
        {noteReadState?.state === "ready" ? <PersonalNotePanel key={problemId} readState={noteReadState} refresh={refreshPersonalNote} renderContent={renderNoteContent} /> : null}
        <section className="content-panel" aria-labelledby="canonical-learning-lifecycle-heading">
          <h2 id="canonical-learning-lifecycle-heading">{t("problem.lifecycle")}</h2>
          <p><strong>{t("problem.currentStatus")}</strong> {learningStatusLabel(canonicalDetail.lifecycle.learningStatus)}</p>
          <NextReviewDue localDate={canonicalDetail.lifecycle.nextReviewDueLocalDate} />
          <div className="action-row">{canonicalDetail.lifecycle.availableActions.map((action) => <button className="secondary-action" disabled={lifecycleAction !== null} key={action} onClick={() => void runLifecycleAction(action)} type="button">{lifecycleAction === action ? t("problem.updating") : lifecycleActionLabel(action)}</button>)}{canonicalDetail.reviewAction ? <button className="primary-action" disabled={startingReview} onClick={() => void beginReview()} type="button">{startingReview ? t("problem.openingReview") : canonicalDetail.reviewAction === "earlyCheck" ? t("problem.startEarly") : canonicalDetail.reviewAction === "continueReview" ? t("problem.continueReview") : t("problem.startReview")}</button> : null}</div>
          {lifecycleMessage ? <p aria-live="polite" className="system-caption">{lifecycleMessage}</p> : null}
          {reviewMessage ? <p aria-live="polite" className="system-caption">{reviewMessage}</p> : null}
        </section>
        <section className="content-panel knowledge-candidates" aria-labelledby="canonical-knowledge-candidates-heading">
          <h2 id="canonical-knowledge-candidates-heading">{t("problem.knowledgeSuggestions")}</h2>
          {knowledgeCandidates.length === 0 ? <p className="safe-note">{t("problem.noSuggestions")}</p> : <ul>{knowledgeCandidates.map((candidate) => <li key={candidate.fingerprint}><div><strong>{candidate.targetRef}</strong><span>{candidate.disposition}</span></div><div className="action-row">{candidate.disposition !== "ignored" && candidate.knowledgeNodeId ? <button disabled={busyCandidate !== null} onClick={() => void acceptCandidate(candidate)} type="button">{t("problem.acceptKnowledge")}</button> : null}{candidate.disposition === "pending" && !candidate.knowledgeNodeId ? <button disabled={busyCandidate !== null} onClick={() => void acceptCandidateIntent(candidate)} type="button">{t("problem.saveIntent")}</button> : null}{candidate.disposition !== "ignored" ? <button className="secondary-action" disabled={busyCandidate !== null} onClick={() => void updateCandidate(candidate, "ignored")} type="button">{t("problem.ignore")}</button> : null}{candidate.disposition !== "pending" ? <button className="secondary-action" disabled={busyCandidate !== null} onClick={() => void updateCandidate(candidate, "pending")} type="button">{t("problem.returnPending")}</button> : null}</div></li>)}</ul>}
          {candidateMessage ? <p aria-live="polite" className="safe-note">{candidateMessage}</p> : null}
        </section>
        <ProblemReviewHistory problemId={problemId} learningStatus={canonicalDetail.lifecycle.learningStatus} />
      </> : null}
      {canonicalDetail.statement.state === "pending" ? <section className="empty-state"><h2>{t("problem.statementPending")}</h2><p>{t("problem.statementPendingDescription")}</p></section> : renderedHtml === null ? <section className="empty-state" aria-busy="true"><p>{t("problem.preparingStatement")}</p></section> : <section className="content-panel statement-view"><div dangerouslySetInnerHTML={{ __html: renderedHtml }} /></section>}
    </div>;
  }
  if (!detail) return <section className="empty-state" aria-busy="true"><h1 ref={headingRef} tabIndex={-1}>{t("problem.loading")}</h1><p>{t("problem.readingSnapshot")}</p></section>;
  return <div className="problem-detail-page">
      <PageHeader eyebrow="M1 · 本地题面快照" headingRef={headingRef} title={detail.index + ". " + displayProblemTitle(detail.index, detail.title)} />
    <section className="content-panel problem-overview">
      <p>
        Codeforces {detail.contestId}{detail.rating ? ` · ${t("problem.rating", { rating: detail.rating })}` : ""}
        {" · "}{detail.identityType === "personal" ? t("problem.personal") : t("problem.lightweight")}
      </p>
      {/^https?:\/\//.test(detail.sourceUrl) ? <ExternalSourceLink url={detail.sourceUrl}>{t("problem.openOriginal")}</ExternalSourceLink> : <p className="system-caption">本地录入题目</p>}
      <ProblemActions key={`${contestId}/${index}`} value={detail} target={{ contestId, index }} onSaved={async () => setDetail(await getLightweightProblemDetail(contestId, index))} onDeleted={() => navigate("/problems", { replace: true })} />
    </section>
    <section className="content-panel" aria-labelledby="external-personal-note-heading">
      <h2 id="external-personal-note-heading">{t("problem.personalMarkdown")}</h2>
      {detail.identityType === "lightweight" ? (
        <button className="primary-action" disabled={creatingNote} onClick={createNote} type="button">
          {creatingNote ? t("problem.creating") : t("problem.createPersonal")}
        </button>
      ) : null}
      {detail.personalNote ? (
        <>
          <p className="safe-note">
            {t("problem.personalMarkdown")}：<code>{displayedNotePath}</code>
          </p>
          {noteReadState?.state === "ready" ? (
            <button className="secondary-action" disabled={openingNote} onClick={openInObsidian} type="button">
              {openingNote ? "正在打开…" : "在 Obsidian 中打开并编辑题解"}
            </button>
          ) : null}
          {openNoteFailed ? (
            <div className="external-open-error" role="alert">
              <p>{t("problem.noteOpenDescription")}</p>
              <div className="action-row">
                <button onClick={openInObsidian} type="button">{t("common.retry")}</button>
                <button onClick={copyNotePath} type="button">{t("problem.copyPath")}</button>
                <button onClick={() => navigate("/settings")} type="button">{t("problem.checkSettings")}</button>
              </div>
              {copyMessage ? <p aria-live="polite" className="system-caption">{copyMessage}</p> : null}
            </div>
          ) : null}
        </>
      ) : null}
      {noteMessage ? <p aria-live="polite" className="system-caption">{noteMessage}</p> : null}
      <NotePromptPanel key={`${contestId}/${index}`} readState={noteReadState} />
    </section>
    {detail.identityType === "personal" ? (
      <section className="content-panel" aria-labelledby="learning-lifecycle-heading">
        <h2 id="learning-lifecycle-heading">{t("problem.lifecycle")}</h2>
        <p><strong>{t("problem.currentStatus")}</strong> {learningStatusLabel(detail.lifecycle.learningStatus)}</p>
        <NextReviewDue localDate={detail.lifecycle.nextReviewDueLocalDate} />
        <div className="action-row">
          {detail.lifecycle.availableActions.map((action) => (
            <button
              className={action === "markUnderstood" || action === "startLearning" || action === "joinUpsolve" ? "primary-action" : "secondary-action"}
              disabled={lifecycleAction !== null}
              key={action}
              onClick={() => void runLifecycleAction(action)}
              type="button"
            >
              {lifecycleAction === action ? t("problem.updating") : lifecycleActionLabel(action)}
            </button>
          ))}
          {detail.reviewAction ? (
            <button className="primary-action" disabled={startingReview} onClick={() => void beginReview()} type="button">
              {startingReview
                ? t("problem.openingReview")
                : detail.reviewAction === "earlyCheck"
                  ? t("problem.startEarly")
                  : detail.reviewAction === "continueReview"
                    ? t("problem.continueReview")
                    : t("problem.startReview")}
            </button>
          ) : null}
        </div>
        {lifecycleMessage ? <p aria-live="polite" className="system-caption">{lifecycleMessage}</p> : null}
        {reviewMessage ? <p aria-live="polite" className="system-caption">{reviewMessage}</p> : null}
      </section>
    ) : null}
    {detail.identityType === "personal" ? (
      <section className="content-panel knowledge-candidates" aria-labelledby="knowledge-candidates-heading">
        <h2 id="knowledge-candidates-heading">{t("problem.knowledgeSuggestions")}</h2>
        <p>这些只是前置知识建议，不是知识节点，也不会直接创建正式关系。接受建议前必须先解析目标，并通过独立的安全补丁流程。</p>
        {knowledgeCandidates.length === 0 ? <p className="safe-note">当前个人题目没有前置知识建议。</p> : <ul>{knowledgeCandidates.map((candidate) => <li key={candidate.fingerprint}><div><strong>{candidate.targetRef}</strong><span>{candidate.disposition === "acceptedIntent" ? candidate.knowledgeNodeId ? "已接受意图 · 已找到对应知识 Markdown" : "已接受意图" : candidate.disposition === "ignored" ? "已忽略" : candidate.knowledgeNodeId ? "待处理 · 已找到对应知识 Markdown" : "待处理 · 没有唯一知识节点"}</span></div><div className="action-row">{candidate.disposition !== "ignored" && candidate.knowledgeNodeId ? <button disabled={busyCandidate !== null} onClick={() => void acceptCandidate(candidate)} type="button">接受现有知识</button> : null}{candidate.disposition === "pending" && !candidate.knowledgeNodeId ? <button disabled={busyCandidate !== null} onClick={() => void acceptCandidateIntent(candidate)} type="button">只保存意图</button> : null}{candidate.disposition !== "ignored" ? <button className="secondary-action" disabled={busyCandidate !== null} onClick={() => void updateCandidate(candidate, "ignored")} type="button">不再建议</button> : null}{candidate.disposition !== "pending" ? <button className="secondary-action" disabled={busyCandidate !== null} onClick={() => void updateCandidate(candidate, "pending")} type="button">退回待处理</button> : null}</div></li>)}</ul>}
        {candidateMessage ? <p aria-live="polite" className="safe-note">{candidateMessage}</p> : null}
      </section>
    ) : null}
    {detail.identityType === "personal" ? (
      <section className="content-panel" aria-labelledby="personal-note-danger-heading">
         <h2 id="personal-note-danger-heading">个人笔记操作</h2>
        {!showDeletePreview ? (
          <button className="secondary-action" onClick={() => setShowDeletePreview(true)} type="button">
            {t("problem.deleteMyNote")}
          </button>
        ) : (
          <div role="alertdialog" aria-labelledby="delete-note-preview-title" aria-describedby="delete-note-preview-description">
             <h3 id="delete-note-preview-title">删除这份个人 Markdown？</h3>
            <div id="delete-note-preview-description">
              <p>{t("problem.deleteDescription")}</p>
              <p>{t("problem.deletePreserved")}</p>
            </div>
            <div className="action-row">
              <button disabled={deletingNote} onClick={() => setShowDeletePreview(false)} type="button">{t("common.cancel")}</button>
              <button disabled={deletingNote} onClick={() => void confirmDeletePersonalNote()} type="button">
                {deletingNote ? t("problem.deleting") : t("problem.deleteNote")}
              </button>
            </div>
          </div>
        )}
      </section>
    ) : null}
    {detail.identityType === "personal" ? (
      noteReadFailed ? (
         <section className="empty-state" role="alert"><h2>个人 Markdown 不可用</h2><p>当前绑定文件无法读取，系统事实已保留。</p></section>
      ) : noteReadState === null ? (
         <section className="empty-state" aria-busy="true"><p>正在读取当前个人 Markdown…</p></section>
      ) : noteReadState.state === "vaultUnavailable" ? (
        <VaultUnavailableNotice />
      ) : noteReadState.state === "locationAnomaly" ? (
        <section className="empty-state" role="status">
           <h2>{t("problem.locationAttention")}</h2>
          <p>{t("problem.locationDescription")}</p>
          <button className="secondary-action" onClick={() => void findRelocationCandidates()} type="button">查找可能的位置</button>
          {relocationCandidates ? relocationCandidates.length ? (
            <ul className="detail-list" aria-label={t("problem.locationsAria")}>
              {relocationCandidates.map((candidate) => <li key={candidate.vaultRelativePath}>
                <span>{candidate.vaultRelativePath}{candidate.occupied ? ` · ${t("problem.alreadyBound")}` : ""}</span>
                <button disabled={candidate.occupied || repairingPath !== null} onClick={() => void confirmRelocationCandidate(candidate.vaultRelativePath)} type="button">
                  {repairingPath === candidate.vaultRelativePath ? "正在重新验证…" : "使用此 Markdown"}
                </button>
              </li>)}
            </ul>
           ) : <p>当前没有可用于手动重新绑定的 Markdown 文件。</p> : null}
          {relocationMessage ? <p aria-live="polite" className="system-caption">{relocationMessage}</p> : null}
          {showMissingNoteDeleteConfirm ? (
            <div role="alertdialog" aria-labelledby="confirm-missing-note-title">
              <h3 id="confirm-missing-note-title">{t("problem.confirmMissingQuestion")}</h3>
              <p>{t("problem.confirmMissingDescription")}</p>
              <div className="action-row">
                <button disabled={confirmingMissingNoteDelete} onClick={() => setShowMissingNoteDeleteConfirm(false)} type="button">{t("common.cancel")}</button>
                <button className="danger-action" disabled={confirmingMissingNoteDelete} onClick={() => void confirmMissingNoteDeleted()} type="button">
                  {confirmingMissingNoteDelete ? t("problem.revalidating") : t("problem.confirmDeleted")}
                </button>
              </div>
            </div>
          ) : <button className="danger-action" onClick={() => setShowMissingNoteDeleteConfirm(true)} type="button">{t("problem.confirmFileDeleted")}</button>}
        </section>
      ) : <PersonalNotePanel key={`${contestId}/${index}`} readState={noteReadState} refresh={refreshPersonalNote} renderContent={renderNoteContent} />
    ) : null}
    <ProblemReviewHistory contestId={contestId} index={index} learningStatus={detail.lifecycle.learningStatus} />
    {detail.statement.state === "pending" ? <section className="empty-state"><h2>{t("problem.statementPending")}</h2><p>{t("problem.statementPendingDescription")}</p></section> : renderedHtml === null ? <section className="empty-state" aria-busy="true"><p>{t("problem.preparingStatement")}</p></section> : <section className="content-panel statement-view"><div className="statement-heading-row"><h2>{t("problem.statementSnapshot")}</h2></div><div dangerouslySetInnerHTML={{ __html: renderedHtml }} /></section>}
  </div>;
}

function NextReviewDue({ localDate }: { localDate: string | null }) {
  return localDate ? <p><strong>{t("problem.nextReview")}</strong> {localDate}</p> : null;
}

function VaultUnavailableNotice() {
  return <section className="empty-state" role="status"><h2>{t("problem.vaultUnavailable")}</h2><p>{t("problem.vaultUnavailableDescription")}</p></section>;
}

const reviewFailureReasonOptions: ReadonlyArray<readonly [ReviewFailureReasonCodeDto, string]> = [
  ["noIdea", "完全没有思路"],
  ["keyPropertyBlocked", "找到方向，但卡在关键性质"],
  ["derivationBlocked", "公式或推导受阻"],
  ["cannotImplement", "知道算法，但无法实现"],
  ["implementationError", "实现错误"],
  ["boundaryError", "边界错误"],
  ["complexityError", "复杂度判断错误"],
  ["other", "其他"],
];

function emptyReviewCompletion(attemptId: string): CompleteReviewInputDto {
  return {
    attemptId,
    finalAc: true,
    firstSubmissionResult: "accepted",
    firstSubmissionOther: null,
    finalResult: "accepted",
    finalResultOther: null,
    totalSubmissions: 1,
    ideaIndependent: true,
    implementationIndependent: true,
    debugIndependence: "notNeeded",
    externalHelp: "none",
    failureReasons: [],
  };
}

function submissionResultOptions() {
  const options: Array<[SubmissionResultDto, string]> = [
    ["accepted", "通过"],
    ["wrongAnswer", "答案错误"],
    ["timeLimitExceeded", "超出时间限制"],
    ["memoryLimitExceeded", "超出内存限制"],
    ["runtimeError", "运行错误"],
    ["compilationError", "编译错误"],
    ["other", "其他"],
  ];
  return options.map(([value, label]) => <option key={value} value={value}>{label}</option>);
}

function ReviewEvidenceCard({ completed }: { completed: CompletedReviewAttemptDto }) {
  return (
    <section className="review-stage review-evidence-card" aria-labelledby="review-evidence-title">
      <p className="eyebrow">复习已完成 · 证据卡片</p>
      <h2 id="review-evidence-title">{reviewJudgementLabel(completed.judgement)}</h2>
      <p>完成日期：{completed.completedLocalDate}。结果由判定规则 v{completed.attempt.judgementRuleVersion} 根据事实推导，不是手动选择。</p>
      <h3>依据</h3>
      <ul>{completed.evidenceCodes.map((code) => <li key={code}>{reviewEvidenceLabel(code)}</li>)}</ul>
      {completed.failureReasons.length ? <><h3>失败原因</h3><ul>{completed.failureReasons.map((reason) => <li key={reason.code}>{reviewFailureReasonLabel(reason)}</li>)}</ul></> : null}
      <h3>下一状态</h3>
      <p>{learningStatusLabel(completed.lifecycle.learningStatus)}{completed.lifecycle.nextReviewDueLocalDate ? ` · 到期日 ${completed.lifecycle.nextReviewDueLocalDate}` : ""}</p>
    </section>
  );
}

function ReviewHistoryEvidenceCard({ item }: { item: ReviewHistoryItemDto | CanonicalReviewHistoryItemDto }) {
  if (item.status === "void") {
    return <section className="review-stage review-evidence-card"><p className="eyebrow">复习历史</p><h2>已作废的误开复习</h2><p>{item.voidReason}</p><p>复习排程没有改变，已查看的帮助仍保留在历史中。</p></section>;
  }
  return <section className="review-stage review-evidence-card"><p className="eyebrow">复习已完成 · 证据卡片</p><h2>{item.judgement ? reviewJudgementLabel(item.judgement) : "已完成"}</h2><p>完成日期：{item.completedLocalDate}。</p><ul>{item.evidenceCodes.map((code) => <li key={code}>{reviewEvidenceLabel(code)}</li>)}</ul></section>;
}

const emptyMasteryEvidence: ProblemMasteryEvidenceDto = {
  recallsProblem: false,
  multipleSolutionsClear: false,
  knowledgeUnderstood: false,
  implementationFluent: false,
  canAdaptOrCreate: false,
  transferSolvedIndependently: false,
};

const masteryEvidenceLabels: ReadonlyArray<readonly [keyof ProblemMasteryEvidenceDto, string]> = [
  ["recallsProblem", "我能回忆起这道题要解决什么问题"],
  ["multipleSolutionsClear", "我能清楚说出多种解题路线"],
  ["knowledgeUnderstood", "相关知识已经真正理解"],
  ["implementationFluent", "我能快速、清晰地完成实现"],
  ["canAdaptOrCreate", "我理解适用场景，并能迁移或创造相关题目"],
  ["transferSolvedIndependently", "我能独立解决相关迁移题"],
];

function ProblemReviewHistory({ contestId = 0, index = "", problemId, learningStatus }: {
  contestId?: number;
  index?: string;
  problemId?: string;
  learningStatus: LightweightProblemDetailDto["lifecycle"]["learningStatus"];
}) {
  const [history, setHistory] = useState<ReviewHistoryDto | CanonicalReviewHistoryDto | null>(null);
  const [masteryDraft, setMasteryDraft] = useState<ProblemMasteryEvidenceDto>(emptyMasteryEvidence);
  const [loading, setLoading] = useState(false);
  const [savingMastery, setSavingMastery] = useState(false);
  const [error, setError] = useState(false);
  const load = () => {
    setLoading(true);
    setError(false);
    (problemId ? getReviewHistoryById(problemId) : getReviewHistory(contestId, index))
      .then((next) => {
        setHistory(next);
        setMasteryDraft(next.mastery?.current ?? emptyMasteryEvidence);
      })
      .catch(() => setError(true))
      .finally(() => setLoading(false));
  };
  const saveMastery = () => {
    if (!history) return;
    setSavingMastery(true);
    setError(false);
    (problemId ? updateProblemMasteryEvidenceById(problemId, masteryDraft) : updateProblemMasteryEvidence(contestId, index, masteryDraft))
      .then((mastery) => setHistory({ ...history, mastery }))
      .catch(() => setError(true))
      .finally(() => setSavingMastery(false));
  };
  const mastery = history?.mastery;
  const achievedCount = Object.values(masteryDraft).filter(Boolean).length;
  return (
    <section className="content-panel" aria-labelledby="review-history-heading">
      <h2 id="review-history-heading">复习历史</h2>
      {!history ? <button className="secondary-action" disabled={loading} onClick={load} type="button">{loading ? "正在加载…" : "加载复习历史"}</button> : null}
      {error ? <p role="alert">复习历史暂时不可用，历史记录没有改变。</p> : null}
      {history ? <>
        <p><strong>历史最佳复习证据：</strong> {history.historicalBestReview ? reviewJudgementLabel(history.historicalBestReview) : "暂无"}</p>
        <section className="mastery-evidence" aria-labelledby="mastery-evidence-heading">
          <h3 id="mastery-evidence-heading">彻底掌握证据</h3>
          <p><strong>当前：</strong> {achievedCount}/6 项证据 · {learningStatusLabel(learningStatus)}</p>
          <p><strong>历史最高：</strong> {mastery?.historicalThoroughlyDigested ? "已彻底掌握" : "尚未彻底掌握"}{mastery?.firstThoroughlyDigestedLocalDate ? ` · 首次达到 ${mastery.firstThoroughlyDigestedLocalDate}` : ""}</p>
          <p className="safe-note">只有 6/6 才算“彻底掌握”。复习结果为“已掌握”不会自动修改这些由用户确认的事实。</p>
          <fieldset>
            <legend>当前证据</legend>
            {masteryEvidenceLabels.map(([key, label]) => <label key={key}><input checked={masteryDraft[key]} onChange={(event) => setMasteryDraft({ ...masteryDraft, [key]: event.target.checked })} type="checkbox" /> {label}</label>)}
          </fieldset>
          <button className="secondary-action" disabled={savingMastery} onClick={saveMastery} type="button">{savingMastery ? "正在保存…" : "保存当前证据"}</button>
        </section>
        {history.attempts.length === 0 ? <p>暂无复习记录。</p> : <ol className="review-history-list">{history.attempts.map((item) => <li key={item.attempt.attemptId}><strong>{item.status === "void" ? "已作废" : item.status === "inProgress" ? "进行中" : item.judgement ? reviewJudgementLabel(item.judgement) : "已完成"}</strong><span>{reviewAttemptTypeLabel(item.attempt.attemptType)} · 开始时间：{item.attempt.startedAtUtc}</span>{item.completionFacts ? <span>最终 AC：{item.completionFacts.finalAc ? "是" : "否"} · 提交次数：{item.completionFacts.totalSubmissions} · 思路独立：{item.completionFacts.ideaIndependent ? "是" : "否"} · 实现独立：{item.completionFacts.implementationIndependent ? "是" : "否"}</span> : null}{item.helpLevels.length ? <span>使用帮助等级：{item.helpLevels.join(", ")}</span> : null}{item.failureReasons.length ? <span>失败原因：{item.failureReasons.map(reviewFailureReasonLabel).join("；")}</span> : null}</li>)}</ol>}
      </> : null}
    </section>
  );
}

function reviewJudgementLabel(judgement: CompletedReviewAttemptDto["judgement"]): string {
  return judgement === "mastered" ? "已掌握" : judgement === "partial" ? "部分掌握" : "未通过";
}

function reviewFailureReasonLabel(reason: { code: ReviewFailureReasonCodeDto; otherText: string | null }): string {
  return reason.code === "other"
    ? `其他：${reason.otherText ?? ""}`
    : reviewFailureReasonOptions.find(([code]) => code === reason.code)?.[1] ?? reason.code;
}

function reviewEvidenceLabel(code: string): string {
  const labels: Record<string, string> = {
    final_ac: "最终提交通过",
    no_final_ac: "没有最终通过的提交",
    controlled_help_l1: "查看了前置知识名称",
    controlled_help_l2: "查看了提示",
    controlled_help_l3: "查看了前置知识内容",
    controlled_help_l4: "查看了旧思路或旧代码",
    controlled_help_l5: "查看了完整题解",
    external_solving_hint: "记录了外部解题提示",
    external_full_solution: "记录了外部完整题解",
    idea_not_independent: "思路不是独立完成",
    implementation_not_independent: "实现不是独立完成",
    debug_not_needed: "不需要调试",
    debug_independent: "独立完成调试",
    debug_solving_help: "调试时使用了解题帮助",
  };
  return labels[code] ?? code;
}

function learningStatusLabel(status: LightweightProblemDetailDto["lifecycle"]["learningStatus"]): string {
  const labels = {
    unstarted: "未进入学习",
    upsolvePending: "待补",
    learning: "补题中",
    waitingColdStart: "已补懂，等待冷启动验证",
    relearning: "回炉中",
    longTermReview: "长期复习",
  } satisfies Record<LightweightProblemDetailDto["lifecycle"]["learningStatus"], string>;
  return labels[status];
}

function lifecycleActionLabel(action: ProblemLifecycleActionDto): string {
  const labels = {
    joinUpsolve: "加入补题",
    startLearning: "开始学习",
    returnToPending: "放回待补",
    markUnderstood: "我已经补懂",
    withdrawUnderstood: "撤回补懂",
    startRelearning: "重新学习",
    stopLearning: "停止学习此题",
  } satisfies Record<ProblemLifecycleActionDto, string>;
  return labels[action];
}

function reviewAttemptTypeLabel(type: ReviewFocusDto["attempt"]["attemptType"]): string {
  const labels = {
    firstColdStart: "首次冷启动复习",
    longTermReview: "长期复习",
    earlyCheck: "提前检查",
  } satisfies Record<ReviewFocusDto["attempt"]["attemptType"], string>;
  return labels[type];
}

function reviewHelpLevelLabel(level: ReviewHelpLevel): string {
  const labels = {
    1: "前置知识名称",
    2: "提示",
    3: "前置知识内容",
    4: "旧思路或代码",
    5: "完整题解",
  } satisfies Record<ReviewHelpLevel, string>;
  return labels[level];
}

function reviewHelpConsequence(consequence: ReviewHelpItemDto["consequence"]): string {
  return consequence === "fail_only" ? "只能判定为未通过" : "最多判定为部分掌握";
}

function sanitizeStatementForRender(html: string, assetUrls: ReadonlyMap<string, string>): string {
  const document = new DOMParser().parseFromString(html, "text/html");
  const allowedTags = new Set(["DIV", "P", "SPAN", "H1", "H2", "H3", "H4", "PRE", "CODE", "UL", "OL", "LI", "TABLE", "THEAD", "TBODY", "TR", "TH", "TD", "BR", "STRONG", "B", "EM", "I", "SUP", "SUB", "A", "IMG", "HR"]);
  for (const element of Array.from(document.body.querySelectorAll("*"))) {
    if (!allowedTags.has(element.tagName)) {
      element.replaceWith(...Array.from(element.childNodes));
      continue;
    }
    for (const attribute of Array.from(element.attributes)) {
      if (!["class", "title", "alt", "href", "src"].includes(attribute.name.toLowerCase())) {
        element.removeAttribute(attribute.name);
      }
    }
    if (element instanceof HTMLImageElement) {
      const localUrl = assetUrls.get(element.getAttribute("src") ?? "");
      if (!localUrl) {
        element.remove();
        continue;
      }
      element.src = localUrl;
    }
    if (element instanceof HTMLAnchorElement) {
      const href = element.getAttribute("href")?.trim() ?? "";
      if (href !== "#" && !/^https:\/\//i.test(href)) element.setAttribute("href", "#");
      element.target = "_blank";
      element.rel = "noreferrer noopener";
    }
  }
  renderCodeforcesMath(document);
  return document.body.innerHTML;
}

function renderNoteContent(html: string): string {
  const document = new DOMParser().parseFromString(sanitizeStatementForRender(html, new Map()), "text/html");
  for (const formula of document.querySelectorAll(".math-inline, .math-display")) {
    if (formula.closest("pre, code")) continue;
    formula.innerHTML = katex.renderToString(formula.textContent ?? "", {
      displayMode: formula.classList.contains("math-display"),
      strict: "ignore", throwOnError: false, trust: false,
    });
  }
  renderCodeforcesMath(document, true);
  return document.body.innerHTML;
}

function renderCodeforcesMath(document: Document, noteMath = false): void {
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  const textNodes: Text[] = [];
  while (walker.nextNode()) {
    const node = walker.currentNode as Text;
    if ((node.data.includes("$$$") || noteMath && node.data.includes("$")) && !node.parentElement?.closest("pre, code, .katex")) {
      textNodes.push(node);
    }
  }

  for (const node of textNodes) {
    const source = node.data;
    const pattern = noteMath ? /\$\$([\s\S]+?)\$\$|(?<![\\$])\$(?!\$)([^\n$]+?)\$(?!\$)/g : /\$\$\$([\s\S]+?)\$\$\$/g;
    const fragment = document.createDocumentFragment();
    let cursor = 0;
    let rendered = false;
    for (const match of source.matchAll(pattern)) {
      const start = match.index ?? 0;
      fragment.append(source.slice(cursor, start));
      const formula = document.createElement("span");
      formula.className = "codeforces-math";
      formula.innerHTML = katex.renderToString(match[1] ?? match[2], {
        displayMode: noteMath ? match[0].startsWith("$$") : source.trim() === match[0],
        strict: "ignore",
        throwOnError: false,
        trust: false,
      });
      fragment.append(formula);
      cursor = start + match[0].length;
      rendered = true;
    }
    if (rendered) {
      fragment.append(source.slice(cursor));
      node.replaceWith(fragment);
    }
  }
}

function NotFoundContent({ pathname, navigate }: { pathname: string; navigate: Navigate }) {
  const headingRef = useRouteFocus<HTMLHeadingElement>();
  return (
    <section className="empty-state">
       <p className="eyebrow">未知路径</p>
       <h1 ref={headingRef} tabIndex={-1}>页面不存在</h1>
      <p>{t("notFound.description", { path: pathname })}</p>
       <button className="primary-action" onClick={() => navigate("/today")} type="button">返回今日计划</button>
    </section>
  );
}

function WorkspaceField({
  label,
  value,
  onChange,
  error,
  describedBy,
  inputRef,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  error: string | null;
  describedBy: string;
  inputRef: RefObject<HTMLInputElement | null>;
}) {
  return (
    <label>
      {label}
      <input
        aria-describedby={error ? describedBy : undefined}
        aria-invalid={Boolean(error)}
        autoComplete="off"
        onChange={(event) => onChange(event.currentTarget.value)}
        ref={inputRef}
        required
        value={value}
      />
      {error ? <span className="field-error" id={describedBy}>{error}</span> : null}
    </label>
  );
}

function ShellLink({
  href,
  active,
  navigate,
  children,
}: {
  href: string;
  active: boolean;
  navigate: Navigate;
  children: ReactNode;
}) {
  const follow = (event: MouseEvent<HTMLAnchorElement>) => {
    if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey) {
      event.preventDefault();
      navigate(href);
    }
  };
  return <a aria-current={active ? "page" : undefined} href={href} onClick={follow}>{children}</a>;
}

function PageHeader({ eyebrow, title, headingRef }: { eyebrow: string; title: string; headingRef: RefObject<HTMLHeadingElement | null> }) {
  return <header className="page-header"><p className="eyebrow">{eyebrow}</p><h1 ref={headingRef} tabIndex={-1}>{title}</h1></header>;
}

function Brand() {
  return <div className="brand-mark" aria-label="ACM-OS"><Flower size={29} weight="duotone" aria-hidden="true" /><span className="brand-name">ACM-OS</span></div>;
}

function focusField(
  field: WorkspacePathField | null,
  refs: Record<WorkspacePathField, RefObject<HTMLInputElement | null>>,
) {
  if (field) refs[field].current?.focus();
}

function useRouteFocus<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  useEffect(() => {
    ref.current?.focus();
  }, []);
  return ref;
}

function foundationCaption(foundation: FoundationStatus): string {
  switch (foundation.state) {
    case "checking": return "检查中";
    case "unavailable": return "不可用";
    case "ready": return "已就绪";
  }
}
