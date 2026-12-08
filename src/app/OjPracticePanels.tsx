import { useEffect, useRef, useState, type ReactNode } from "react";
import {
  disconnectOjAccount, listOjAccounts, ojPlatforms, syncOjAccount,
  type OjAccount, type OjPlatform,
} from "../ipc/oj-practice";
import "./oj-practice.css";

const platformNames = { codeforces: "Codeforces", atcoder: "AtCoder", luogu: "洛谷" };
const syncDate = new Intl.DateTimeFormat("zh-CN", { dateStyle: "short", timeStyle: "short" });

function errorMessage(cause: unknown) {
  const code = typeof cause === "object" && cause !== null && "code" in cause ? cause.code : cause;
  switch (code) {
    case "oj_invalid_account": return "请填写有效的用户名或洛谷数字 UID。";
    case "oj_account_not_found": return "找不到这个公开账号，请核对用户名或 UID。";
    case "oj_rate_limited": return "平台请求过于频繁，请稍后重试。";
    case "oj_remote_unavailable": return "暂时无法访问平台，请检查网络后重试。";
    case "oj_invalid_response": return "平台没有返回可识别的数据，请稍后重试。";
    case "oj_history_too_large": return "这次同步无法完整读取提交历史，已保留原同步记录。";
    case "oj_account_changed": return "账号状态已变化，请重新打开此页面后重试。";
    case "stale_vault_context": return "工作区已切换，请在当前工作区重试。";
    default: return "暂时无法读取或保存OJ 账号数据，请重试。";
  }
}

function OjDisclosure({ label, children }: { label: string; children: ReactNode }) {
  const [visited, setVisited] = useState(false);
  return <details className="settings-disclosure oj-disclosure" onToggle={(event) => {
    if (event.currentTarget.open) setVisited(true);
  }}>
    <summary>{label}</summary>
    {visited && children}
  </details>;
}

function useAccounts() {
  const [accounts, setAccounts] = useState<OjAccount[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [request, setRequest] = useState(0);
  useEffect(() => {
    let active = true;
    listOjAccounts().then((rows) => { if (active) setAccounts(rows); })
      .catch((cause: unknown) => { if (active) setError(errorMessage(cause)); });
    return () => { active = false; };
  }, [request]);
  const retry = () => { setError(null); setRequest((value) => value + 1); };
  return { accounts, error, retry };
}

export function OjAccountsSettings() {
  return <OjDisclosure label="OJ 账号同步"><AccountForms /></OjDisclosure>;
}

function AccountForms() {
  const { accounts, error, retry } = useAccounts();
  return <div className="oj-panel">
    <p>按工作区保存账号。同步公开过题记录，无需密码或 Cookie。</p>
    {error ? <div><p role="alert">{error}</p><button className="secondary-action" onClick={retry} type="button">重试</button></div>
      : accounts === null ? <p role="status">正在读取账号…</p>
      : ojPlatforms.map((platform) => <AccountForm key={platform} platform={platform}
          initial={accounts.find((row) => row.platform === platform) ?? null} />)}
  </div>;
}

function AccountForm({ platform, initial }: { platform: OjPlatform; initial: OjAccount | null }) {
  const [account, setAccount] = useState(initial);
  const [handle, setHandle] = useState(initial?.handle ?? "");
  const [busy, setBusy] = useState<"sync" | "disconnect" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const inFlight = useRef(false);
  const name = platformNames[platform];

  async function apply(action: "sync" | "disconnect") {
    if (inFlight.current) return;
    inFlight.current = true;
    setBusy(action);
    setError(null);
    try {
      if (action === "sync") {
        const synced = await syncOjAccount(platform, handle);
        setAccount(synced);
        setHandle(synced.handle);
      } else if (account) {
        await disconnectOjAccount(platform, account.revision);
        setAccount(null);
        setHandle("");
      }
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      inFlight.current = false;
      setBusy(null);
    }
  }

  return <form className="oj-account" onSubmit={(event) => { event.preventDefault(); void apply("sync"); }}>
    <div className="oj-fields">
      <label>{name} {platform === "luogu" ? "UID" : "用户名"}
        <input autoComplete="off" disabled={busy !== null} inputMode={platform === "luogu" ? "numeric" : "text"}
          maxLength={32} onInput={(event) => setHandle(event.currentTarget.value)} required value={handle} />
      </label>
      <button className="primary-action" disabled={busy !== null || !handle.trim()} type="submit">
        {busy === "sync" ? "同步中…" : account && !account.complete && handle.trim().toLowerCase() === account.handle.toLowerCase() ? "继续同步" : "同步"}
      </button>
      {account && <button aria-label={`解绑 ${name}`} className="secondary-action" disabled={busy !== null}
        onClick={() => void apply("disconnect")} type="button">解绑</button>}
    </div>
    <p role="status">{account ? <>
      {account.handle} · {account.acceptedCount} 道已通过{account.rating !== null && ` · Rating ${account.rating}`}
      {` · ${syncDate.format(new Date(account.syncedAt))}`}
      {!account.complete && " · 仍有记录待更新"}
    </> : "未同步"}</p>
    {error && <p className="error-message" role="alert">{error}</p>}
  </form>;
}
