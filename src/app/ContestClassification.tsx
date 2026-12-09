import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  createContestLibraryPlacement,
  createContestLibrarySeries,
  listContestLibraryFamilies,
  listContestLibraryPlacements,
  listContestLibrarySeries,
  removeContestLibraryPlacement,
  updateContestLibraryPlacement,
  type ContestLibraryFamilyDto,
  type ContestLibraryPlacementDto,
  type ContestLibrarySeriesDto,
} from "../ipc/contest";

export function ContestClassification({ contestId, errorMessage }: {
  contestId: number;
  errorMessage: (error: unknown) => string;
}) {
  const [placements, setPlacements] = useState<ContestLibraryPlacementDto[] | null>(null);
  const [loadFailed, setLoadFailed] = useState(false);
  const [revision, setRevision] = useState(0);
  const [editor, setEditor] = useState<"new" | ContestLibraryPlacementDto | null>(null);
  const [families, setFamilies] = useState<ContestLibraryFamilyDto[]>([]);
  const [series, setSeries] = useState<ContestLibrarySeriesDto[] | "failed" | null>(null);
  const [seriesRevision, setSeriesRevision] = useState(0);
  const [familyId, setFamilyId] = useState<number | null>(null);
  const [seriesId, setSeriesId] = useState<number | null>(null);
  const [seriesDraft, setSeriesDraft] = useState<string | null>(null);
  const [creatingSeries, setCreatingSeries] = useState(false);
  const [removeTarget, setRemoveTarget] = useState<ContestLibraryPlacementDto | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState("");
  const familySelect = useRef<HTMLSelectElement>(null);
  const pending = useRef(false);
  const editing = editor !== null;
  const busy = saving || creatingSeries;

  useEffect(() => {
    let active = true;
    listContestLibraryPlacements(contestId).then((rows) => {
      if (active) { setPlacements(rows); setLoadFailed(false); }
    }).catch(() => { if (active) setLoadFailed(true); });
    return () => { active = false; };
  }, [contestId, revision]);

  useEffect(() => {
    if (!editing) return;
    let active = true;
    familySelect.current?.focus();
    listContestLibraryFamilies().then((rows) => { if (active) setFamilies(rows); })
      .catch((cause) => { if (active) setError(errorMessage(cause)); });
    return () => { active = false; };
  }, [editing, errorMessage]);

  useEffect(() => {
    if (!editing || familyId === null) return;
    let active = true;
    listContestLibrarySeries(familyId).then((rows) => { if (active) setSeries(rows); })
      .catch(() => { if (active) setSeries("failed"); });
    return () => { active = false; };
  }, [editing, familyId, seriesRevision]);

  const begin = (placement: "new" | ContestLibraryPlacementDto) => {
    setNotice("");
    setError(null);
    setFamilyId(placement === "new" ? null : placement.familyId);
    setSeriesId(placement === "new" ? null : placement.seriesId);
    setSeries(null);
    setSeriesDraft(null);
    setEditor(placement);
  };

  const createSeries = async () => {
    const name = seriesDraft?.trim();
    if (!name || familyId === null || !Array.isArray(series) || pending.current) return;
    pending.current = true;
    setCreatingSeries(true);
    setError(null);
    try {
      const created = await createContestLibrarySeries(familyId, name);
      setSeries([...series, created]);
      setSeriesId(created.seriesId);
      setSeriesDraft(null);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      pending.current = false;
      setCreatingSeries(false);
    }
  };

  const save = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!editor || familyId === null || seriesDraft !== null || pending.current) return;
    pending.current = true;
    setSaving(true);
    setError(null);
    try {
      const saved = editor === "new"
        ? await createContestLibraryPlacement({ contestId, familyId, seriesId, yearId: null, ordinal: null })
        : await updateContestLibraryPlacement({
            placementId: editor.placementId, familyId, seriesId, yearId: editor.yearId, ordinal: editor.ordinal,
          });
      setPlacements((current) => editor === "new"
        ? [...(current ?? []), saved]
        : (current ?? []).map((row) => row.placementId === saved.placementId ? saved : row));
      setEditor(null);
      setNotice("分类已保存。");
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      pending.current = false;
      setSaving(false);
    }
  };

  const remove = async () => {
    if (!removeTarget || pending.current) return;
    pending.current = true;
    setSaving(true);
    setError(null);
    try {
      await removeContestLibraryPlacement(removeTarget.placementId);
      setPlacements((current) => (current ?? []).filter((row) => row.placementId !== removeTarget.placementId));
      setRemoveTarget(null);
      setNotice("分类已移除。");
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      pending.current = false;
      setSaving(false);
    }
  };

  return (
    <div className="contest-classification">
      <div className="contest-archive-year">
        <p>比赛分类 {placements?.length === 0 ? <strong>未设置</strong> : null}</p>
        {placements ? <button className="secondary-action" disabled={editing || removeTarget !== null} onClick={() => begin("new")} type="button">{placements.length ? "添加分类" : "设置分类"}</button> : null}
        {loadFailed ? <button className="secondary-action" onClick={() => { setLoadFailed(false); setRevision((value) => value + 1); }} type="button">重试加载分类</button> : null}
      </div>
      {placements?.length ? <ul className="placement-list">
        {placements.map((row) => (
          <li key={row.placementId}>
            <div><strong>{row.familyName}</strong>{row.seriesName ? <span>系列 · {row.seriesName}</span> : null}</div>
            <div className="action-row">
              <button className="secondary-action" disabled={editing || removeTarget !== null} onClick={() => begin(row)} type="button">修改分类</button>
              <button className="text-button" disabled={editing || removeTarget !== null} onClick={() => { setError(null); setNotice(""); setRemoveTarget(row); }} type="button">移除分类</button>
            </div>
          </li>
        ))}
      </ul> : null}
      {editor ? <form aria-label="设置比赛分类" className="placement-form contest-edit-form" onSubmit={save}>
        <label>分类<select disabled={busy} onChange={(event) => {
          setFamilyId(event.currentTarget.value ? Number(event.currentTarget.value) : null);
          setSeriesId(null);
          setSeries(null);
          setSeriesDraft(null);
          setError(null);
        }} ref={familySelect} required value={familyId ?? ""}>
          <option value="">请选择分类</option>
          {families.map((family) => <option key={family.familyId} value={family.familyId}>{family.displayName}</option>)}
        </select></label>
        <div className="contest-series-field">
          <label>系列（可选）<select disabled={busy || !Array.isArray(series) || (series.length === 0 && seriesId === null)} onChange={(event) => setSeriesId(event.currentTarget.value ? Number(event.currentTarget.value) : null)} value={seriesId ?? ""}>
            <option value="">{familyId === null ? "请先选择分类" : series === null ? "正在加载系列…" : series === "failed" ? "系列加载失败" : series.length || seriesId !== null ? "不设置系列" : "暂无系列"}</option>
            {seriesId !== null && editor !== "new" && (!Array.isArray(series) || !series.some((row) => row.seriesId === seriesId)) ? <option value={seriesId}>{editor.seriesName}</option> : null}
            {Array.isArray(series) && series.map((row) => <option key={row.seriesId} value={row.seriesId}>{row.displayName}</option>)}
          </select></label>
          {series === "failed" ? <button className="secondary-action" disabled={busy} onClick={() => { setSeries(null); setSeriesRevision((value) => value + 1); }} type="button">重试加载系列</button> : null}
          {Array.isArray(series) && seriesDraft === null ? <button className="secondary-action" disabled={busy} onClick={() => { setSeriesDraft(""); setError(null); }} type="button">新建系列</button> : null}
        </div>
        {seriesDraft !== null ? <div className="action-row contest-series-create">
          <label>系列名称<input autoFocus disabled={busy} onInput={(event) => setSeriesDraft(event.currentTarget.value)} onKeyDown={(event) => {
            if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
            event.preventDefault();
            void createSeries();
          }} value={seriesDraft} /></label>
          <button className="secondary-action" disabled={busy || !seriesDraft.trim()} onClick={() => void createSeries()} type="button">{creatingSeries ? "正在创建…" : "创建系列"}</button>
          <button className="text-button" disabled={busy} onClick={() => { setSeriesDraft(null); setError(null); }} type="button">取消新建</button>
        </div> : null}
        <div className="action-row">
          <button className="primary-action" disabled={busy || familyId === null || seriesDraft !== null} type="submit">{saving ? "正在保存…" : "保存分类"}</button>
          <button className="secondary-action" disabled={busy} onClick={() => { setEditor(null); setError(null); }} type="button">取消</button>
        </div>
      </form> : null}
      {removeTarget ? <div className="action-row" role="group" aria-label="确认移除分类">
        <p>移除「{removeTarget.familyName}」分类？</p>
        <button className="secondary-action" disabled={saving} onClick={() => void remove()} type="button">确认移除</button>
        <button className="secondary-action" disabled={saving} onClick={() => { setRemoveTarget(null); setError(null); }} type="button">取消</button>
      </div> : null}
      {error ? <p className="error-copy" role="alert">{error}</p> : null}
      {notice ? <p role="status">{notice}</p> : null}
    </div>
  );
}
