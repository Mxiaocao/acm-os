import { useEffect, useRef, useState, type FormEvent } from "react";
import { editContest, type ContestDetailDto } from "../ipc/contest";
import { ContestClassification } from "./ContestClassification";
import { ExternalSourceLink } from "./ExternalSourceLink";

const contestUrl = (id: string | number) => `https://codeforces.com/contest/${id}`;

const editErrors: Record<string, string> = {
  contest_identity_in_use: "这个比赛 ID 已有比赛或题目记录。请核对 ID 后再保存。",
  invalid_contest_identity: "请输入有效的比赛 ID。",
  contest_title_required: "请输入比赛标题。",
  contest_url_invalid: "请输入有效的 HTTP 或 HTTPS 链接。",
  contest_date_invalid: "请输入有效的比赛日期。",
  contest_date_required: "这场比赛已完成赛后整理，请填写比赛日期。",
  contest_year_invalid: "请输入 1 至 9999 之间的年份。",
};

export function ContestDetailsEditor({ detail, onSaved, classificationErrorMessage }: {
  detail: ContestDetailDto;
  onSaved: (detail: ContestDetailDto) => void;
  classificationErrorMessage: (error: unknown) => string;
}) {
  const [mode, setMode] = useState<"info" | "year" | null>(null);
  const [draft, setDraft] = useState({ id: "", title: "", date: "", sourceUrl: "", year: "" });
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const pending = useRef(false);
  const initialField = useRef<HTMLInputElement>(null);
  const editorTrigger = useRef<HTMLButtonElement>(null);
  const yearTrigger = useRef<HTMLButtonElement>(null);
  const yearFromDate = detail.contestDate?.slice(0, 4);

  useEffect(() => {
    if (mode) initialField.current?.focus();
  }, [mode]);

  const begin = (nextMode: "info" | "year") => {
    setNotice(null);
    setError(null);
    setDraft({
      id: String(detail.contestId),
      title: detail.title,
      date: detail.contestDate ?? "",
      sourceUrl: detail.sourceUrl,
      year: detail.archiveYear == null ? "" : String(detail.archiveYear),
    });
    setMode(nextMode);
  };

  const close = () => {
    const trigger = mode === "year" ? yearTrigger : editorTrigger;
    setMode(null);
    queueMicrotask(() => trigger.current?.focus());
  };

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (pending.current) return;
    const newContestId = Number(draft.id);
    if (!Number.isSafeInteger(newContestId) || newContestId < 1) {
      setError(editErrors.invalid_contest_identity);
      return;
    }
    pending.current = true;
    setSaving(true);
    setError(null);
    try {
      const next = await editContest({
        contestId: detail.contestId,
        newContestId,
        title: draft.title,
        sourceUrl: draft.sourceUrl,
        date: draft.date || null,
        archiveYear: draft.year ? Number(draft.year) : null,
      });
      onSaved(next);
      setNotice(mode === "year" ? "归档年份已保存。" : "比赛信息已保存。");
      close();
    } catch (cause) {
      const code = typeof cause === "string" ? cause : cause instanceof Error ? cause.message : "";
      setError(editErrors[code] ?? "保存失败，请重试。");
    } finally {
      pending.current = false;
      setSaving(false);
    }
  };

  return (
    <section className="content-panel contest-details-editor" aria-labelledby="contest-details-heading">
      <div className="contest-placement-panel__header">
        <div>
          <h2 id="contest-details-heading">比赛信息</h2>
          <p>Codeforces {detail.contestId} · {detail.contestDate ?? "日期未填写"} · {detail.importStatus === "complete" ? "导入完整" : "导入不完整"} · {detail.factsStatus === "completed" ? "赛后整理已完成" : "待赛后整理"}</p>
        </div>
        <div className="action-row">
          <button className="secondary-action" disabled={mode !== null} onClick={() => begin("info")} ref={editorTrigger} type="button">编辑比赛</button>
          <ExternalSourceLink url={detail.sourceUrl}>打开原比赛</ExternalSourceLink>
        </div>
      </div>
      <div className="contest-archive-year">
        <p>归档年份 <strong>{detail.archiveYear ?? yearFromDate ?? "未填写"}</strong></p>
        <button className="secondary-action" disabled={mode !== null} onClick={() => begin("year")} ref={yearTrigger} type="button">修改年份</button>
      </div>
      {mode ? (
        <form aria-label={mode === "year" ? "修改归档年份" : "编辑比赛信息"} className="placement-form contest-edit-form" onSubmit={submit}>
          {mode === "year" ? (
            <label>归档年份<input disabled={saving} min="1" max="9999" onInput={(event) => setDraft({ ...draft, year: event.currentTarget.value })} placeholder={yearFromDate ?? "未填写"} ref={initialField} type="number" value={draft.year} /><small>留空时按比赛日期归档。</small></label>
          ) : (
            <>
              <label>比赛 ID<input disabled={saving} min="1" onInput={(event) => {
                const id = event.currentTarget.value;
                setDraft((current) => ({ ...current, id, sourceUrl: current.sourceUrl === contestUrl(current.id) ? contestUrl(id) : current.sourceUrl }));
              }} ref={initialField} required type="number" value={draft.id} /></label>
              <label>比赛标题<input disabled={saving} onInput={(event) => setDraft({ ...draft, title: event.currentTarget.value })} required value={draft.title} /></label>
              <label>比赛日期<input disabled={saving} onInput={(event) => setDraft({ ...draft, date: event.currentTarget.value })} required={detail.contestDate !== null} type="date" value={draft.date} /></label>
              <label>原比赛链接<input disabled={saving} onInput={(event) => setDraft({ ...draft, sourceUrl: event.currentTarget.value })} required type="url" value={draft.sourceUrl} /></label>
            </>
          )}
          {error ? <p className="error-copy" role="alert">{error}</p> : null}
          <div className="action-row">
            <button className="primary-action" disabled={saving} type="submit">{saving ? "正在保存…" : "保存修改"}</button>
            <button className="secondary-action" disabled={saving} onClick={close} type="button">取消</button>
          </div>
        </form>
      ) : null}
      {notice ? <p role="status">{notice}</p> : null}
      <ContestClassification contestId={detail.contestId} errorMessage={classificationErrorMessage} />
    </section>
  );
}
