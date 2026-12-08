import { ArrowRight, CalendarDots, ChartBar, Target } from "@phosphor-icons/react";
import { useEffect, useState, type RefObject } from "react";
import { listOjAccounts, ojPlatforms, type OjAccount } from "../ipc/oj-practice";
import { loadTrainingOverview, type TrainingOverviewDto } from "../ipc/training-overview";
import { parseCalendarDate } from "./calendar-dates";
import { TrainingRating } from "./TrainingRating";
import "./training-overview.css";

const number = new Intl.NumberFormat("zh-CN");
const dateLabel = new Intl.DateTimeFormat("zh-CN", { month: "long", day: "numeric", weekday: "long" });
const shortDate = new Intl.DateTimeFormat("zh-CN", { month: "numeric", day: "numeric" });
const syncDate = new Intl.DateTimeFormat("zh-CN", { month: "numeric", day: "numeric", hour: "2-digit", minute: "2-digit" });
const weekdays = ["一", "二", "三", "四", "五", "六", "日"];

const platforms = {
  codeforces: { name: "Codeforces", short: "CF", color: "#ae426b" },
  atcoder: { name: "AtCoder", short: "AT", color: "#7862a5" },
  luogu: { name: "洛谷", short: "LG", color: "#2e806b" },
};

export function TrainingOverview({ headingRef, navigate }: {
  headingRef: RefObject<HTMLHeadingElement | null>;
  navigate: (path: string) => void;
}) {
  const [summary, setSummary] = useState<TrainingOverviewDto | null>(null);
  const [accounts, setAccounts] = useState<OjAccount[] | null>(null);
  const [summaryError, setSummaryError] = useState(false);
  const [accountsError, setAccountsError] = useState(false);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    loadTrainingOverview().then((view) => { if (active) setSummary(view); })
      .catch(() => { if (active) setSummaryError(true); });
    listOjAccounts().then((rows) => { if (active) setAccounts(rows); })
      .catch(() => { if (active) setAccountsError(true); });
    return () => { active = false; };
  }, [attempt]);

  const codeforces = accounts?.find((row) => row.platform === "codeforces");
  const openSettings = () => navigate("/settings");

  return <div className="training-overview">
    <header className="training-header">
      <div>
        {summary && <time dateTime={summary.today}>{dateLabel.format(parseCalendarDate(summary.today))}</time>}
        <h1 ref={headingRef} tabIndex={-1}>训练总览</h1>
      </div>
      <div className="training-actions">
        <button className="secondary-action" type="button" onClick={openSettings}>管理 OJ 账号</button>
        <button className="primary-action" type="button" onClick={() => navigate("/today")}>进入今日计划<ArrowRight size={17} aria-hidden="true" /></button>
      </div>
    </header>

    {(summaryError || accountsError) && <div className="training-load-error" role="status">
      <span>{summaryError && accountsError ? "暂时无法读取工作区概览。" : summaryError ? "暂时无法读取训练记录。" : "暂时无法读取 OJ 账号。"}</span>
      <button className="secondary-action" type="button" onClick={() => {
        setSummaryError(false); setAccountsError(false); setAttempt((value) => value + 1);
      }}>重新读取</button>
    </div>}

    <PlatformTotals accounts={accounts} unavailable={accountsError} />

    <div className="training-columns">
      <div className="training-main">
        <TrainingRating key={codeforces?.revision ?? "no-account"} account={codeforces} accountsReady={accounts !== null || accountsError} />
      </div>
      <aside className="training-side" aria-label="工作区训练安排">
        <TodayProgress plan={summary?.plan} unavailable={summaryError} openToday={() => navigate("/today")} />
        <TrainingWeek summary={summary} unavailable={summaryError} openCalendar={() => navigate("/calendar")} />
        {summary && <section className="training-card" aria-labelledby="training-review-title">
          <header className="training-card-heading">
            <h2 id="training-review-title"><CalendarDots aria-hidden="true" size={18} />本周待复习</h2>
            <span>{summary.reviewCount} 道</span>
          </header>
          {summary.reviews.length ? <ul className="training-reviews">{summary.reviews.map((entry) => <li key={entry.problemId}>
            <button className="training-text-button" type="button" onClick={() => navigate(`/problems/id/${entry.problemId}`)}>{entry.title}</button>
            <time className={entry.dueDate < summary.today ? "training-overdue" : undefined} dateTime={entry.dueDate}>
              {entry.dueDate < summary.today ? "逾期" : shortDate.format(parseCalendarDate(entry.dueDate))}
            </time>
          </li>)}</ul> : <p className="training-muted">本周没有待复习题目。</p>}
        </section>}
      </aside>
    </div>
  </div>;
}

function PlatformTotals({ accounts, unavailable }: { accounts: OjAccount[] | null; unavailable: boolean }) {
  const rows = ojPlatforms.map((platform) => ({ platform, ...platforms[platform], account: accounts?.find((row) => row.platform === platform) }));
  const total = rows.reduce((sum, row) => sum + (row.account?.acceptedCount ?? 0), 0);
  let share = 0;
  const ring = rows.flatMap((row) => {
    const count = row.account?.acceptedCount ?? 0;
    if (!count || !total) return [];
    const from = share;
    share += count * 100 / total;
    return [`${row.color} ${from}% ${share}%`];
  });

  return <section className="training-card training-platforms" aria-labelledby="training-platform-title">
    <header className="training-card-heading">
      <h2 id="training-platform-title">平台战绩</h2>
      <span>{accounts ? `已同步 ${accounts.length} / ${ojPlatforms.length} 个平台` : unavailable ? "账号暂不可用" : "正在读取账号…"}</span>
    </header>
    <div className="training-platform-body">
      <ul className="training-platform-list">{rows.map(({ account, color, name, platform, short }) => <li key={platform} style={{ "--platform-color": color } as React.CSSProperties}>
        <div className="training-platform-label"><span aria-hidden="true">{short}</span><h3>{name}</h3></div>
        {account ? <>
          <div className="training-platform-handle training-mono" title={account.handle}>{account.handle}</div>
          <div className="training-platform-metric"><b>{number.format(account.acceptedCount)}</b><span>道已通过</span></div>
          <p>{account.complete ? <>同步于 <time dateTime={account.syncedAt}>{syncDate.format(new Date(account.syncedAt))}</time></> : "已同步部分记录"}</p>
        </> : <p className="training-platform-unbound">{accounts ? "未绑定账号" : unavailable ? "暂不可用" : "读取中"}</p>}
      </li>)}</ul>
      <div className="training-total-ring" style={ring.length ? { backgroundImage: `conic-gradient(${ring.join(", ")})` } : undefined}>
        <div><strong>{accounts?.length ? number.format(total) : "—"}</strong><span>各站过题合计</span></div>
      </div>
    </div>
  </section>;
}

function TodayProgress({ plan, unavailable, openToday }: { plan: TrainingOverviewDto["plan"] | undefined; unavailable: boolean; openToday: () => void }) {
  return <section className="training-card" aria-labelledby="training-today-title">
    <header className="training-card-heading">
      <h2 id="training-today-title"><Target aria-hidden="true" size={18} />今日进度</h2>
      {plan && <span>{plan.plannedMinutes} 分钟已安排</span>}
    </header>
    {plan && plan.total > 0 ? <>
      <p className="training-progress-count"><strong>{plan.completed}</strong><span> / {plan.total} 项已完成</span></p>
      <progress aria-label="今日任务完成进度" max={plan.total} value={plan.completed} />
    </> : <p className="training-muted">{plan ? "今天暂无计划任务。" : plan === null ? "今天还没有学习计划。" : unavailable ? "今日计划暂不可用。" : "正在读取计划…"}</p>}
    <button className="training-text-button training-card-link" type="button" onClick={openToday}>查看今日计划<ArrowRight size={14} aria-hidden="true" /></button>
  </section>;
}

function TrainingWeek({ summary, unavailable, openCalendar }: { summary: TrainingOverviewDto | null; unavailable: boolean; openCalendar: () => void }) {
  const week = summary?.week ?? [];
  const total = week.reduce((sum, day) => sum + day.problemCount, 0);
  const max = Math.max(1, ...week.map((day) => day.problemCount));
  return <section className="training-card" aria-labelledby="training-week-title">
    <header className="training-card-heading">
      <h2 id="training-week-title"><ChartBar aria-hidden="true" size={18} />本周训练量</h2>
      {summary && <span>{number.format(total)} 道次</span>}
    </header>
    {summary ? <ol className="training-week" aria-label="从周一到周日的已完成题目数">{week.map((day, index) => {
      const future = day.date > summary.today;
      const current = day.date === summary.today;
      return <li key={day.date} className={current ? "training-current-day" : undefined} aria-current={current ? "date" : undefined}>
        <span className="training-week-value">{future ? "—" : day.problemCount}</span>
        <span className="training-week-track" aria-hidden="true"><span style={{ height: day.problemCount ? `${day.problemCount / max * 100}%` : "0" }} /></span>
        <time dateTime={day.date} aria-label={`${shortDate.format(parseCalendarDate(day.date))} 星期${weekdays[index]}${future ? "，未到" : ""}`}>{weekdays[index]}</time>
      </li>;
    })}</ol> : <p className="training-muted">{unavailable ? "本周训练量暂不可用。" : "正在读取本周训练记录…"}</p>}
    <button className="training-text-button training-card-link" type="button" onClick={openCalendar}>学习月历<ArrowRight size={14} aria-hidden="true" /></button>
  </section>;
}
